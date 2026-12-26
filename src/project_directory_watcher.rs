//! OS-backed project directory notifications.
//! Events are coalesced by ProjectPanelRefreshHandle.
use crate::project_panel_api::ProjectPanelRefreshHandle;
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// Owns the notification lifetime of one watcher, independently of the OS callback.
struct WatcherNotificationGate {
    refresh: Arc<Mutex<Option<ProjectPanelRefreshHandle>>>,
}

impl WatcherNotificationGate {
    /// Enable notifications to the supplied shared refresh handle.
    fn new(refresh: ProjectPanelRefreshHandle) -> Self {
        Self {
            refresh: Arc::new(Mutex::new(Some(refresh))),
        }
    }

    /// Return a callback that may outlive the owner and run on another thread.
    /// Checking the lifetime and publishing a refresh must share the same lock.
    fn callback(&self) -> impl Fn() + Send + 'static + use<> {
        let refresh = Arc::clone(&self.refresh);
        move || {
            let refresh = refresh.lock().expect("watcher notification gate poisoned");
            if let Some(handle) = refresh.as_ref() {
                handle.invalidate_application_project_panel();
            }
        }
    }
}

impl Drop for WatcherNotificationGate {
    /// Disable future notifications without consuming shared pending requests.
    fn drop(&mut self) {
        let mut refresh = self
            .refresh
            .lock()
            .expect("watcher notification gate poisoned");
        *refresh = None;
    }
}

pub struct ProjectDirectoryWatcher {
    // Fields are dropped in declaration order: disable the callback before
    // releasing the OS watcher, including when watch registration fails.
    _notification_gate: WatcherNotificationGate,
    _watcher: RecommendedWatcher,
    paths: Vec<PathBuf>,
    root: PathBuf,
    requested_paths: Vec<PathBuf>,
}

impl ProjectDirectoryWatcher {
    pub fn start(
        root: &Path,
        relative_paths: &[PathBuf],
        refresh: ProjectPanelRefreshHandle,
    ) -> notify::Result<Self> {
        let canonical_root = std::fs::canonicalize(root)?;
        let mut requested_paths = relative_paths.to_vec();
        requested_paths.sort();
        requested_paths.dedup();
        let mut paths = Vec::new();
        for relative in relative_paths {
            if relative.as_os_str().is_empty()
                || relative
                    .components()
                    .any(|component| !matches!(component, std::path::Component::Normal(_)))
            {
                return Err(notify::Error::generic("invalid project directory path"));
            }
            let target = canonical_root.join(relative);
            if !target.exists() {
                // Watch the project root so a missing mount can appear later.
                continue;
            }
            let canonical = std::fs::canonicalize(&target)?;
            if !canonical.starts_with(&canonical_root) || !canonical.is_dir() {
                return Err(notify::Error::generic("directory outside project root"));
            }
            if !paths.contains(&canonical) {
                paths.push(canonical);
            }
        }
        let notification_gate = WatcherNotificationGate::new(refresh);
        let publish = notification_gate.callback();
        let watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| match event {
                Ok(_) => publish(),
                Err(error) => {
                    tracing::warn!(target: "wfide::project_panel", ?error, "directory watch error");
                }
            })?;
        let mut directory_watcher = Self {
            _notification_gate: notification_gate,
            _watcher: watcher,
            paths,
            root: canonical_root,
            requested_paths,
        };
        // Watching the root also survives removal and recreation of mount directories.
        // Individual directory watches are lost when the watched directory is deleted.
        if !directory_watcher.requested_paths.is_empty() {
            directory_watcher
                ._watcher
                .watch(&directory_watcher.root, RecursiveMode::Recursive)?;
            directory_watcher.paths = vec![directory_watcher.root.clone()];
        }
        Ok(directory_watcher)
    }

    /// Keep an existing watcher when the project and requested mounts are unchanged.
    pub fn matches(&self, root: &Path, relative_paths: &[PathBuf]) -> bool {
        let Ok(root) = std::fs::canonicalize(root) else {
            return false;
        };
        let mut requested = relative_paths.to_vec();
        requested.sort();
        requested.dedup();
        self.root == root && self.requested_paths == requested
    }

    pub fn watched_paths(&self) -> &[PathBuf] {
        &self.paths
    }
}

#[cfg(test)]
mod tests;
