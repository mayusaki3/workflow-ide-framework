use crate::{
    framework_settings::FrameworkSettings,
    project::{
        ApplicationMetadata, PROJECT_FORMAT_VERSION, ProjectContext, ProjectFile, ProjectMetadata,
    },
    project_adapter_erased::ErasedApplicationProjectAdapter,
    project_lifecycle::ProjectSession,
    project_open::{
        FrameworkSettingsOpen, ProjectOpenResult, inspect_generation_paths, open_project,
        open_requires_user_decision, open_session,
    },
    project_resource::NewProjectStoragePolicy,
    project_save::save_project,
    project_save_as::save_project_as,
    project_save_generation::{
        GenerationSaveIdentity, ProjectStorageFormat, detect_project_storage_format,
        save_project_generation, save_project_generation_as,
    },
    resource_registry::ResourceRegistry,
    workspace::{WorkspaceError, WorkspaceRegistry},
    workspace_dock::{
        WorkspaceDockProjection, restore_workspace_layout, snapshot_workspace_layout,
    },
};
use std::collections::BTreeMap;

type GenerationApplicationSnapshot = Vec<(std::path::PathBuf, Vec<u8>)>;

/// One-shot authorization for a candidate inspected by this controller.
struct PendingOpen {
    context: ProjectContext,
    result: ProjectOpenResult,
    generation: Option<(ProjectContext, GenerationApplicationSnapshot)>,
}

fn snapshot_generation_application(
    directory: &std::path::Path,
) -> Result<GenerationApplicationSnapshot, String> {
    fn visit(
        root: &std::path::Path,
        current: &std::path::Path,
        files: &mut GenerationApplicationSnapshot,
    ) -> Result<(), String> {
        let entries = std::fs::read_dir(current).map_err(|error| error.to_string())?;
        for entry in entries {
            let entry = entry.map_err(|error| error.to_string())?;
            let path = entry.path();
            let kind = entry.file_type().map_err(|error| error.to_string())?;
            if kind.is_symlink() {
                return Err("generation application contains a symbolic link".into());
            }
            if kind.is_dir() {
                visit(root, &path, files)?;
            } else if kind.is_file() {
                let relative = path.strip_prefix(root).map_err(|error| error.to_string())?;
                files.push((
                    relative.to_path_buf(),
                    std::fs::read(&path).map_err(|error| error.to_string())?,
                ));
            } else {
                return Err("generation application contains an unsupported entry".into());
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    visit(directory, directory, &mut files)?;
    files.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(files)
}

// Preserve the public enum's payload shape for existing application consumers.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum ProjectCommandResult {
    Completed,
    NeedsSaveLocation,
    NeedsOpenDecision(ProjectOpenResult),
    NeedsDirtyConfirmation,
    Failed(String),
}

pub struct ProjectController {
    application_id: String,
    application_name: String,
    pub session: Option<ProjectSession>,
    pub project_file: Option<ProjectFile>,
    pub framework_settings: FrameworkSettings,
    pub resource_registry: ResourceRegistry,
    registry_refresh: Option<crate::project_panel_api::ProjectPanelRefreshHandle>,
    pending_open: Option<PendingOpen>,
}

impl ProjectController {
    pub fn new(application_id: impl Into<String>, application_name: impl Into<String>) -> Self {
        Self {
            application_id: application_id.into(),
            application_name: application_name.into(),
            session: None,
            project_file: None,
            framework_settings: FrameworkSettings::default(),
            resource_registry: ResourceRegistry::default(),
            registry_refresh: None,
            pending_open: None,
        }
    }

    pub fn new_project(
        &mut self,
        name: impl Into<String>,
        language: impl Into<String>,
        description: Option<String>,
        policy: NewProjectStoragePolicy,
        root: Option<ProjectContext>,
        application: &mut dyn ErasedApplicationProjectAdapter,
    ) -> ProjectCommandResult {
        self.pending_open = None;
        let name = name.into();
        let language = language.into();
        let session = match ProjectSession::new_project(policy, root) {
            Ok(session) => session,
            Err(_) => return ProjectCommandResult::NeedsSaveLocation,
        };
        let initialization = if let Some(context) = session.context() {
            application.initialize_project(context)
        } else {
            application.initialize_unsaved_project()
        };
        if let Err(error) = initialization {
            return ProjectCommandResult::Failed(error);
        }
        self.project_file = Some(self.project_template(name, language, description));
        self.framework_settings = FrameworkSettings::default();
        self.resource_registry = ResourceRegistry::default();
        self.session = Some(session);
        ProjectCommandResult::Completed
    }

    /// Inspect and, if no decision is required, activate the candidate project.
    /// confirmed_dirty permits replacement but never clears the existing Dirty state.
    pub fn open(
        &mut self,
        context: ProjectContext,
        application: &mut dyn ErasedApplicationProjectAdapter,
        confirmed_dirty: bool,
    ) -> ProjectCommandResult {
        self.pending_open = None;
        if self.has_unsaved_changes() && !confirmed_dirty {
            return ProjectCommandResult::NeedsDirtyConfirmation;
        }
        let storage_format = match detect_project_storage_format(&context) {
            Ok(format) => format,
            Err(error) => return ProjectCommandResult::Failed(format!("{error:?}")),
        };
        // Resolve once so inspection and activation refer to the same generation.
        let generation_paths = if storage_format == ProjectStorageFormat::Generation {
            match crate::project_save_generation::resolve_validated_committed_paths(
                &context,
                &self.application_id,
                |_| Ok(()),
            ) {
                Ok(Some(paths)) => Some(paths),
                Ok(None) => {
                    return ProjectCommandResult::Failed(
                        "committed generation disappeared during Open".into(),
                    );
                }
                Err(error) => return ProjectCommandResult::Failed(format!("{error:?}")),
            }
        } else {
            None
        };
        let result = match &generation_paths {
            None => open_project(&context, &self.application_id, application),
            Some(paths) => {
                inspect_generation_paths(&context, &self.application_id, application, paths)
            }
        };
        let result = match result {
            Ok(result) => result,
            Err(error) => return ProjectCommandResult::Failed(format!("{error:?}")),
        };
        // Generation data cannot yet be saved through ProjectController. Until
        // generation-aware Save is connected, only clean snapshots may be opened.
        if storage_format == ProjectStorageFormat::Generation
            && (!matches!(
                result.application_compatibility,
                crate::project_resource::ProjectDataCompatibility::Compatible
            ) || !matches!(
                result.application_consistency,
                crate::project_resource::ProjectDataConsistency::Consistent
            ))
        {
            return ProjectCommandResult::Failed(
                "generation application must be compatible and consistent".into(),
            );
        }
        let generation = if let Some(paths) = generation_paths {
            let snapshot = match snapshot_generation_application(&paths.application_directory) {
                Ok(snapshot) => snapshot,
                Err(error) => return ProjectCommandResult::Failed(error),
            };
            let data_context = ProjectContext::new(
                paths
                    .project_file
                    .parent()
                    .expect("generation project has parent"),
            );
            Some((data_context, snapshot))
        } else {
            None
        };
        self.pending_open = Some(PendingOpen {
            context: context.clone(),
            result: result.clone(),
            generation,
        });
        if open_requires_user_decision(&result) {
            return ProjectCommandResult::NeedsOpenDecision(result);
        }
        self.accept_open(context, result, application, confirmed_dirty)
    }

    /// Discard the inspected candidate without affecting the active project.
    pub(crate) fn discard_pending_open(&mut self) {
        self.pending_open = None;
    }

    /// Activate an inspected candidate. All fallible Framework preparation
    /// precedes Application activation; failure leaves active state unchanged.
    pub fn accept_open(
        &mut self,
        context: ProjectContext,
        result: ProjectOpenResult,
        application: &mut dyn ErasedApplicationProjectAdapter,
        confirmed_dirty: bool,
    ) -> ProjectCommandResult {
        // Consume the one-shot authorization even if validation below fails.
        let pending = self.pending_open.take();
        if self.has_unsaved_changes() && !confirmed_dirty {
            return ProjectCommandResult::NeedsDirtyConfirmation;
        }
        let Some(pending) = pending else {
            return ProjectCommandResult::Failed("Open requires controller inspection".into());
        };
        if pending.context != context || pending.result != result {
            return ProjectCommandResult::Failed("Open candidate does not match inspection".into());
        }
        let data_context = match (detect_project_storage_format(&context), pending.generation) {
            (Ok(ProjectStorageFormat::Legacy), None) => {
                let current = std::fs::read_to_string(context.project_file_path())
                    .ok()
                    .and_then(|text| ProjectFile::from_toml(&text, &self.application_id).ok());
                if current.as_ref() != Some(&result.project_file) {
                    return ProjectCommandResult::Failed(
                        "project metadata changed or became unreadable since inspection".into(),
                    );
                }
                context.clone()
            }
            (
                Ok(ProjectStorageFormat::Generation),
                Some((expected_context, expected_application)),
            ) => {
                use crate::project_save_generation::resolve_validated_committed_paths;
                let paths =
                    match resolve_validated_committed_paths(&context, &self.application_id, |_| {
                        Ok(())
                    }) {
                        Ok(Some(paths)) => paths,
                        Ok(None) => {
                            return ProjectCommandResult::Failed(
                                "committed generation disappeared during acceptance".into(),
                            );
                        }
                        Err(error) => return ProjectCommandResult::Failed(format!("{error:?}")),
                    };
                let data_context = ProjectContext::new(
                    paths
                        .project_file
                        .parent()
                        .expect("generation project has parent"),
                );
                if data_context != expected_context {
                    return ProjectCommandResult::Failed(
                        "committed generation changed since inspection".into(),
                    );
                }
                match snapshot_generation_application(&paths.application_directory) {
                    Ok(current) if current == expected_application => {}
                    Ok(_) => {
                        return ProjectCommandResult::Failed(
                            "generation application changed since inspection".into(),
                        );
                    }
                    Err(error) => return ProjectCommandResult::Failed(error),
                }
                let committed = match std::fs::read_to_string(&paths.project_file)
                    .ok()
                    .and_then(|text| ProjectFile::from_toml(&text, &self.application_id).ok())
                {
                    Some(file) => file,
                    None => {
                        return ProjectCommandResult::Failed(
                            "cannot read committed generation metadata".into(),
                        );
                    }
                };
                let settings = match std::fs::read_to_string(&paths.framework_settings)
                    .ok()
                    .and_then(|text| FrameworkSettings::from_toml(&text).ok())
                {
                    Some(settings) => settings,
                    None => {
                        return ProjectCommandResult::Failed(
                            "cannot read committed generation settings".into(),
                        );
                    }
                };
                if result.project_file != committed
                    || result.framework_settings != FrameworkSettingsOpen::Loaded(settings)
                    || !matches!(
                        result.application_compatibility,
                        crate::project_resource::ProjectDataCompatibility::Compatible
                    )
                    || !matches!(
                        result.application_consistency,
                        crate::project_resource::ProjectDataConsistency::Consistent
                    )
                {
                    return ProjectCommandResult::Failed(
                        "generation Open result does not match a clean committed snapshot".into(),
                    );
                }
                data_context
            }
            (Err(error), _) => return ProjectCommandResult::Failed(format!("{error:?}")),
            _ => return ProjectCommandResult::Failed("project storage format changed".into()),
        };
        let session = match open_session(context.clone(), &result) {
            Ok(session) => session,
            Err(error) => return ProjectCommandResult::Failed(format!("{error:?}")),
        };
        let settings = match &result.framework_settings {
            FrameworkSettingsOpen::Loaded(settings) => settings.clone(),
            _ => FrameworkSettings::default(),
        };
        let registry = match settings.to_registry() {
            Ok(registry) => registry,
            Err(error) => return ProjectCommandResult::Failed(format!("{error:?}")),
        };
        if let Err(error) = application.open_project_data(
            &context,
            &data_context,
            result.project_file.application.data_version.as_deref(),
        ) {
            return ProjectCommandResult::Failed(error);
        }
        self.framework_settings = settings;
        self.resource_registry = registry;
        self.project_file = Some(result.project_file);
        self.session = Some(session);
        ProjectCommandResult::Completed
    }

    /// Borrow the active Framework-owned registry through a synchronous,
    /// project-scoped API. The returned facade cannot outlive this borrow.
    pub fn registry_access(&mut self) -> Result<RegistryAccess<'_>, &'static str> {
        if self.session.is_none() {
            return Err("no project is open");
        }
        Ok(RegistryAccess { controller: self })
    }

    /// Connect registry mutations to the coalescing Project Panel refresh mechanism.
    pub fn set_registry_refresh_handle(
        &mut self,
        handle: crate::project_panel_api::ProjectPanelRefreshHandle,
    ) {
        self.registry_refresh = Some(handle);
    }

    fn notify_registry_changed(&self) {
        if let Some(handle) = &self.registry_refresh {
            handle.invalidate_application_project_panel();
        }
    }

    /// Read-only snapshot of resources owned by the active project.
    pub fn resource_registry(&self) -> Option<&ResourceRegistry> {
        self.session.as_ref().map(|_| &self.resource_registry)
    }

    /// Register a resource in the active project, reusing the ID of an existing reference.
    /// A generated ID is stable after Save/Open and independent of Project Panel node IDs.
    pub fn register_resource(
        &mut self,
        reference: crate::project_resource::ResourceReference,
    ) -> Result<String, &'static str> {
        if self.session.is_none() {
            return Err("no project is open");
        }
        if let Some(existing) = self.resource_registry.find_by_reference(&reference) {
            return Ok(existing.resource_id.clone());
        }
        static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let id = loop {
            let sequence = NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let timestamp = chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default();
            let candidate = format!("resource-{timestamp:x}-{sequence:x}");
            if self.resource_registry.find_by_id(&candidate).is_none() {
                break candidate;
            }
        };
        self.resource_registry.register(id.clone(), reference);
        if let Some(session) = self.session.as_mut() {
            session.mark_framework_dirty();
        }
        self.notify_registry_changed();
        Ok(id)
    }

    /// Change a registered reference without changing its stable ID.
    /// Reject collisions instead of merging distinct resource identities.
    pub fn update_resource_reference(
        &mut self,
        resource_id: &str,
        reference: crate::project_resource::ResourceReference,
    ) -> Result<bool, &'static str> {
        if self.session.is_none() {
            return Err("no project is open");
        }
        let Some(old) = self.resource_registry.find_by_id(resource_id) else {
            return Err("resource ID not found");
        };
        if old.reference == reference {
            return Ok(false);
        }
        if self
            .resource_registry
            .find_by_reference(&reference)
            .is_some()
        {
            return Err("resource reference already registered");
        }
        let old_reference = old.reference.clone();
        self.resource_registry
            .replace_reference(&old_reference, reference);
        if let Some(session) = self.session.as_mut() {
            session.mark_framework_dirty();
        }
        self.notify_registry_changed();
        Ok(true)
    }

    /// Capture the live layout of every workspace before saving the project.
    /// The settings map is replaced only when every snapshot succeeds.
    pub fn capture_workspace_layouts(
        &mut self,
        registry: &WorkspaceRegistry,
        projections: &BTreeMap<String, WorkspaceDockProjection>,
    ) -> Result<(), WorkspaceError> {
        let mut layouts = BTreeMap::new();
        for workspace in registry.iter() {
            let projection = projections
                .get(&workspace.id)
                .ok_or(WorkspaceError::InvalidContainerTarget)?;
            layouts.insert(
                workspace.id.clone(),
                snapshot_workspace_layout(workspace, projection)?,
            );
        }
        self.framework_settings.workspace_layouts = layouts;
        self.framework_settings.selected_workspace_id = Some(registry.selected_id().to_owned());
        Ok(())
    }

    /// Restore layouts from the opened project's framework settings.
    /// Workspaces without stored layout keep their application-defined defaults.
    /// The caller must register panel instances before invoking this method.
    pub fn restore_project_workspace_layouts(
        &self,
        registry: &mut WorkspaceRegistry,
    ) -> Result<BTreeMap<String, WorkspaceDockProjection>, WorkspaceError> {
        let mut restored = BTreeMap::new();
        // Validate all snapshots on a detached registry before touching the live registry.
        // The live registry is changed only after every workspace succeeds.
        let mut candidate = registry.clone();
        // UI-created workspaces are project-owned and may not exist in a fresh host.
        // Recreate them on the detached registry before validating their layouts.
        // Application-owned workspaces must still be registered by the application.
        for id in self.framework_settings.workspace_layouts.keys() {
            if candidate.get(id).is_none() && id.starts_with("user.workspace.") {
                let ordinal = id.strip_prefix("user.workspace.").unwrap_or_default();
                if ordinal.is_empty() || !ordinal.chars().all(|ch| ch.is_ascii_digit()) {
                    return Err(WorkspaceError::WorkspaceNotFound(id.clone()));
                }
                candidate.register(id.clone(), format!("Workspace {ordinal}"))?;
            }
        }
        for (id, layout) in &self.framework_settings.workspace_layouts {
            let projection = restore_workspace_layout(&mut candidate, id, layout)?;
            restored.insert(id.clone(), projection);
        }
        if let Some(id) = self.framework_settings.selected_workspace_id.as_deref()
            && candidate.get(id).is_some()
        {
            candidate.select(id)?;
        }
        *registry = candidate;
        Ok(restored)
    }

    pub fn save(
        &mut self,
        application: &mut dyn ErasedApplicationProjectAdapter,
        save_id: &str,
        saved_at: &str,
    ) -> ProjectCommandResult {
        let Some(session) = self.session.as_mut() else {
            return ProjectCommandResult::Failed("no project is open".into());
        };
        let Some(context) = session.context().cloned() else {
            return ProjectCommandResult::NeedsSaveLocation;
        };
        // Generation projects must never be written through the legacy save path.
        // An invalid committed pointer also fails closed.
        let storage_format = match detect_project_storage_format(&context) {
            Ok(format) => format,
            Err(error) => return ProjectCommandResult::Failed(format!("{error:?}")),
        };
        let Some(project_file) = self.project_file.as_mut() else {
            return ProjectCommandResult::Failed("project metadata is unavailable".into());
        };
        let mut settings = self.framework_settings.clone();
        settings.resources = self
            .resource_registry
            .entries()
            .iter()
            .map(crate::framework_settings::StoredResourceEntry::from_resource)
            .collect();
        let result = match storage_format {
            ProjectStorageFormat::Legacy => save_project(
                session,
                &context,
                project_file,
                &settings,
                application,
                save_id,
                saved_at,
            )
            .map_err(|error| format!("{error:?}")),
            ProjectStorageFormat::Generation => {
                // A unique generation ID must not be derived solely from the
                // caller's save ID: retries and repeated saves are permitted.
                static NEXT_GENERATION: std::sync::atomic::AtomicU64 =
                    std::sync::atomic::AtomicU64::new(1);
                let sequence = NEXT_GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let timestamp = chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default();
                let generation_id = format!("gen-{timestamp:x}-{sequence:x}");
                save_project_generation(
                    session,
                    &context,
                    project_file,
                    &settings,
                    application,
                    GenerationSaveIdentity {
                        generation_id: &generation_id,
                        save_id,
                        saved_at,
                    },
                )
                .map_err(|error| format!("{error:?}"))
            }
        };
        match result {
            Ok(()) => {
                self.framework_settings = settings;
                ProjectCommandResult::Completed
            }
            Err(error) => ProjectCommandResult::Failed(error),
        }
    }

    pub fn save_as(
        &mut self,
        destination: ProjectContext,
        project_name: impl Into<String>,
        application: &mut dyn ErasedApplicationProjectAdapter,
        save_id: &str,
        saved_at: &str,
    ) -> ProjectCommandResult {
        let Some(session) = self.session.as_mut() else {
            return ProjectCommandResult::Failed("no project is open".into());
        };
        // Save As still uses the legacy adapter and must not copy a committed
        // generation or overwrite a destination with one.
        if let Some(ref source) = session.context().cloned() {
            match detect_project_storage_format(source) {
                Ok(ProjectStorageFormat::Legacy) => {}
                Ok(ProjectStorageFormat::Generation) => {
                    let Some(project_file) = self.project_file.as_mut() else {
                        return ProjectCommandResult::Failed(
                            "project metadata is unavailable".into(),
                        );
                    };
                    let mut settings = self.framework_settings.clone();
                    settings.resources = self
                        .resource_registry
                        .entries()
                        .iter()
                        .map(crate::framework_settings::StoredResourceEntry::from_resource)
                        .collect();
                    let mut candidate = project_file.clone();
                    candidate.project.name = project_name.into();
                    static NEXT_SAVE_AS_GENERATION: std::sync::atomic::AtomicU64 =
                        std::sync::atomic::AtomicU64::new(1);
                    let sequence =
                        NEXT_SAVE_AS_GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let timestamp = chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default();
                    let generation_id = format!("gen-{timestamp:x}-{sequence:x}");
                    let result = save_project_generation_as(
                        session,
                        source,
                        &destination,
                        &mut candidate,
                        &settings,
                        application,
                        GenerationSaveIdentity {
                            generation_id: &generation_id,
                            save_id,
                            saved_at,
                        },
                    );
                    return match result {
                        Ok(()) => {
                            *project_file = candidate;
                            self.framework_settings = settings;
                            ProjectCommandResult::Completed
                        }
                        Err(error) => ProjectCommandResult::Failed(format!("{error:?}")),
                    };
                }
                Err(error) => return ProjectCommandResult::Failed(format!("{error:?}")),
            }
        }
        match detect_project_storage_format(&destination) {
            Ok(ProjectStorageFormat::Legacy) => {}
            Ok(ProjectStorageFormat::Generation) => {
                return ProjectCommandResult::Failed(
                    "cannot overwrite generation project through legacy Save As".into(),
                );
            }
            Err(error) => return ProjectCommandResult::Failed(format!("{error:?}")),
        }
        let Some(project_file) = self.project_file.as_mut() else {
            return ProjectCommandResult::Failed("project metadata is unavailable".into());
        };
        let previous_name = std::mem::replace(&mut project_file.project.name, project_name.into());
        let mut settings = self.framework_settings.clone();
        settings.resources = self
            .resource_registry
            .entries()
            .iter()
            .map(crate::framework_settings::StoredResourceEntry::from_resource)
            .collect();
        let result = save_project_as(
            session,
            destination,
            project_file,
            &settings,
            application,
            save_id,
            saved_at,
        );
        if result.is_err() {
            project_file.project.name = previous_name;
        }
        match result {
            Ok(()) => {
                self.framework_settings = settings;
                ProjectCommandResult::Completed
            }
            Err(error) => ProjectCommandResult::Failed(format!("{error:?}")),
        }
    }

    pub fn close(&mut self, confirmed_dirty: bool) -> ProjectCommandResult {
        if self.has_unsaved_changes() && !confirmed_dirty {
            return ProjectCommandResult::NeedsDirtyConfirmation;
        }
        self.session = None;
        self.pending_open = None;
        self.project_file = None;
        self.framework_settings = FrameworkSettings::default();
        self.resource_registry = ResourceRegistry::default();
        ProjectCommandResult::Completed
    }

    /// Shared unsaved-change notification for framework and application edits.
    /// Repeated notifications are harmless. Without an open project this is a no-op.
    pub fn mark_unsaved(&mut self) {
        if let Some(session) = self.session.as_mut() {
            session.mark_application_dirty();
        }
    }

    /// Storage availability is independent of whether project data is dirty.
    pub fn has_stored_project(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.context().is_some())
    }

    pub fn has_unsaved_changes(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.dirty.is_dirty())
    }

    pub fn is_open(&self) -> bool {
        self.session.is_some()
    }

    pub fn project_name(&self) -> Option<&str> {
        self.project_file
            .as_ref()
            .map(|file| file.project.name.as_str())
    }

    pub fn project_description(&self) -> Option<&str> {
        self.project_file
            .as_ref()
            .and_then(|file| file.project.description.as_deref())
    }

    pub fn update_project_metadata(
        &mut self,
        name: impl Into<String>,
        description: Option<String>,
    ) -> ProjectCommandResult {
        let Some(project_file) = self.project_file.as_mut() else {
            return ProjectCommandResult::Failed("no project is open".into());
        };
        let name = name.into();
        if name.trim().is_empty() {
            return ProjectCommandResult::Failed("project name is required".into());
        }
        project_file.project.name = name.trim().to_owned();
        project_file.project.description = description.and_then(|value| {
            let value = value.trim().to_owned();
            (!value.is_empty()).then_some(value)
        });
        if let Some(session) = self.session.as_mut() {
            session.mark_metadata_dirty();
        }
        ProjectCommandResult::Completed
    }

    fn project_template(
        &self,
        name: String,
        language: String,
        description: Option<String>,
    ) -> ProjectFile {
        ProjectFile {
            project: ProjectMetadata {
                format_version: PROJECT_FORMAT_VERSION,
                name,
                description,
                language: language.clone(),
                save_id: String::new(),
                saved_at: String::new(),
            },
            application: ApplicationMetadata {
                id: self.application_id.clone(),
                name: self.application_name.clone(),
                description: None,
                language,
                data_version: None,
            },
        }
    }
}

/// Synchronous application-facing operations on the active Framework registry.
/// This facade borrows the controller and cannot be retained across project switches.
pub struct RegistryAccess<'a> {
    controller: &'a mut ProjectController,
}

impl RegistryAccess<'_> {
    pub fn register(
        &mut self,
        reference: crate::project_resource::ResourceReference,
    ) -> Result<String, &'static str> {
        self.controller.register_resource(reference)
    }

    pub fn find_by_id(&self, id: &str) -> Option<&crate::project_resource::ResourceEntry> {
        self.controller
            .resource_registry()
            .and_then(|registry| registry.find_by_id(id))
    }

    pub fn find_by_reference(
        &self,
        reference: &crate::project_resource::ResourceReference,
    ) -> Option<&crate::project_resource::ResourceEntry> {
        self.controller
            .resource_registry()
            .and_then(|registry| registry.find_by_reference(reference))
    }

    pub fn update_reference(
        &mut self,
        id: &str,
        reference: crate::project_resource::ResourceReference,
    ) -> Result<bool, &'static str> {
        self.controller.update_resource_reference(id, reference)
    }
}

#[cfg(test)]
mod unsaved_notification_tests {
    use super::ProjectController;
    use crate::project_lifecycle::ProjectSession;

    #[test]
    fn close_discards_registry_entries() {
        use crate::project_resource::{ResourceReference, ResourceScope};
        let mut controller = ProjectController::new("sample", "Sample");
        controller.session = Some(ProjectSession::default());
        controller.resource_registry.register(
            "resource-1",
            ResourceReference::new(ResourceScope::Project, "robot.urdf").unwrap(),
        );
        assert_eq!(controller.resource_registry.entries().len(), 1);
        assert_eq!(
            controller.close(true),
            super::ProjectCommandResult::Completed
        );
        assert!(controller.resource_registry.entries().is_empty());
    }

    #[test]
    fn framework_settings_round_trip_restores_registry_entries() {
        use crate::project_resource::{ResourceReference, ResourceScope};
        let mut controller = ProjectController::new("sample", "Sample");
        controller.resource_registry.register(
            "resource-1",
            ResourceReference::new(ResourceScope::Project, "robot.urdf").unwrap(),
        );
        let mut settings = controller.framework_settings.clone();
        settings.resources = controller
            .resource_registry
            .entries()
            .iter()
            .map(crate::framework_settings::StoredResourceEntry::from_resource)
            .collect();
        let restored = settings.to_registry().unwrap();
        assert_eq!(restored, controller.resource_registry);
    }

    #[test]
    fn registry_registration_reuses_id_and_marks_framework_dirty() {
        use crate::project_resource::{ResourceReference, ResourceScope};
        let mut controller = ProjectController::new("sample", "Sample");
        controller.session = Some(ProjectSession::default());
        let reference = ResourceReference::new(ResourceScope::Project, "robot.urdf").unwrap();
        let id = controller.register_resource(reference.clone()).unwrap();
        assert_eq!(controller.register_resource(reference).unwrap(), id);
        assert_eq!(controller.resource_registry.entries().len(), 1);
        assert!(controller.session.as_ref().unwrap().dirty.framework);
    }

    #[test]
    fn registry_reference_update_preserves_id_and_rejects_collision() {
        use crate::project_resource::{ResourceReference, ResourceScope};
        let mut controller = ProjectController::new("sample", "Sample");
        controller.session = Some(ProjectSession::default());
        let first = ResourceReference::new(ResourceScope::Project, "first.urdf").unwrap();
        let second = ResourceReference::new(ResourceScope::Project, "second.urdf").unwrap();
        let moved = ResourceReference::new(ResourceScope::Project, "moved.urdf").unwrap();
        let id = controller.register_resource(first).unwrap();
        controller.register_resource(second.clone()).unwrap();
        assert!(controller.update_resource_reference(&id, second).is_err());
        assert!(
            controller
                .update_resource_reference(&id, moved.clone())
                .unwrap()
        );
        assert_eq!(
            controller
                .resource_registry
                .find_by_id(&id)
                .unwrap()
                .reference,
            moved
        );
        assert!(!controller.update_resource_reference(&id, moved).unwrap());
    }

    #[test]
    fn registry_operations_require_open_project() {
        use crate::project_resource::{ResourceReference, ResourceScope};
        let mut controller = ProjectController::new("sample", "Sample");
        let reference = ResourceReference::new(ResourceScope::Project, "robot.urdf").unwrap();
        assert!(controller.register_resource(reference.clone()).is_err());
        assert!(
            controller
                .update_resource_reference("missing", reference)
                .is_err()
        );
        assert!(controller.resource_registry().is_none());
    }

    #[test]
    fn notification_without_open_project_is_noop() {
        let mut controller = ProjectController::new("sample", "Sample");
        controller.mark_unsaved();
        assert!(!controller.has_unsaved_changes());
    }

    #[test]
    fn notification_is_idempotent() {
        let mut controller = ProjectController::new("sample", "Sample");
        controller.session = Some(ProjectSession::default());
        assert!(!controller.has_unsaved_changes());
        controller.mark_unsaved();
        controller.mark_unsaved();
        assert!(controller.has_unsaved_changes());
    }
}
