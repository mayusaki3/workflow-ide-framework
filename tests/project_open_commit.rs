//! SAVE-RECOVERY-UT-SPEC-02-001: Open activation and Dirty confirmation.

use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
use workflow_ide_framework::{
    framework_settings::{FrameworkSettings, StoredResourceEntry, StoredResourceScope},
    project::{
        ApplicationMetadata, PROJECT_FORMAT_VERSION, ProjectContext, ProjectFile, ProjectMetadata,
    },
    project_adapter::ApplicationProjectAdapter,
    project_controller::{ProjectCommandResult, ProjectController},
    project_resource::{ProjectDataCompatibility, ProjectDataConsistency, ProjectDirtyState},
    project_save::ApplicationSaveResult,
    project_save_generation::{
        begin_generation, committed_path, generation_path, validate_and_commit_generation,
    },
    resource_journal::{ResourceOperationJournal, StoredExecutionRoute, StoredOperationKind},
};

const APP_ID: &str = "org.example.open-commit";

/// Isolated fixture; cleanup runs even if an assertion panics.
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "wfide-open-commit-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn context(&self, name: &str) -> ProjectContext {
        let path = self.0.join(name);
        fs::create_dir(&path).unwrap();
        ProjectContext::new(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Construct a real saved project with a distinct Registry entry and payload.
fn metadata(name: &str, version: Option<&str>) -> ProjectFile {
    ProjectFile {
        project: ProjectMetadata {
            format_version: PROJECT_FORMAT_VERSION,
            name: name.into(),
            description: None,
            language: "en-US".into(),
            save_id: "save-1".into(),
            saved_at: "now".into(),
        },
        application: ApplicationMetadata {
            id: APP_ID.into(),
            name: "Open test".into(),
            description: None,
            language: "en-US".into(),
            data_version: version.map(str::to_owned),
        },
    }
}
fn settings(name: &str) -> FrameworkSettings {
    FrameworkSettings {
        save_id: Some("save-1".into()),
        resources: vec![StoredResourceEntry {
            resource_id: name.into(),
            scope: StoredResourceScope::Project,
            path: PathBuf::from(format!("{name}.urdf")),
        }],
        ..Default::default()
    }
}
fn legacy(context: &ProjectContext, name: &str, version: Option<&str>) {
    fs::create_dir_all(context.framework_directory()).unwrap();
    fs::create_dir_all(context.application_directory()).unwrap();
    fs::write(
        context.project_file_path(),
        metadata(name, version).to_toml().unwrap(),
    )
    .unwrap();
    fs::write(
        context.framework_settings_path(),
        settings(name).to_toml().unwrap(),
    )
    .unwrap();
    fs::write(context.application_directory().join("data"), name).unwrap();
}
fn generation(context: &ProjectContext, pending: bool) -> ProjectContext {
    // The legacy payload is deliberately different to detect a wrong read location.
    legacy(context, "stale-legacy", Some("legacy"));
    let stage = begin_generation(context, "snapshot").unwrap();
    fs::create_dir_all(stage.join("application")).unwrap();
    fs::write(stage.join("application/data"), "generation").unwrap();
    fs::write(
        stage.join("project.toml"),
        metadata("generation", Some("gen-v1")).to_toml().unwrap(),
    )
    .unwrap();
    fs::write(
        stage.join("framework_settings.toml"),
        settings("generation").to_toml().unwrap(),
    )
    .unwrap();
    validate_and_commit_generation(context, "snapshot", APP_ID, "save-1", |_| Ok(())).unwrap();
    if pending {
        ResourceOperationJournal {
            format_version: 1,
            operation_id: "pending".into(),
            kind: StoredOperationKind::Delete,
            execution_route: StoredExecutionRoute::Framework,
            items: vec![],
            application: None,
        }
        .save(context)
        .unwrap();
    }
    ProjectContext::new(generation_path(context, "snapshot").unwrap())
}

/// Captures real load arguments and ordering without changing active data on inspection.
#[derive(Default)]
struct App {
    active: String,
    calls: Vec<&'static str>,
    opened: Vec<(ProjectContext, ProjectContext, Option<String>)>,
    fail: Option<&'static str>,
    converted: bool,
    incompatible: bool,
    inconsistent: Option<bool>,
    rescue_enabled: bool,
    generation_result: Option<(ProjectDataCompatibility, ProjectDataConsistency)>,
}
impl ApplicationProjectAdapter for App {
    type Error = String;
    fn initialize_project(&mut self, _: &ProjectContext) -> Result<(), String> {
        Ok(())
    }
    fn inspect_project_data(
        &mut self,
        _: &ProjectContext,
        _: Option<&str>,
    ) -> Result<ProjectDataCompatibility, String> {
        self.calls.push("inspect");
        if self.fail == Some("inspect") {
            return Err("inspect failure".into());
        }
        if self.incompatible {
            return Ok(ProjectDataCompatibility::Incompatible {
                reason: None,
                handled: false,
            });
        }
        if self.converted {
            return Ok(ProjectDataCompatibility::Converted {
                reason: None,
                handled: false,
            });
        }
        Ok(ProjectDataCompatibility::Compatible)
    }
    fn check_project_consistency(
        &mut self,
        _: &ProjectContext,
    ) -> Result<ProjectDataConsistency, String> {
        self.calls.push("consistency");
        if self.fail == Some("consistency") {
            return Err("consistency failure".into());
        }
        if let Some(can_open) = self.inconsistent {
            return Ok(ProjectDataConsistency::Inconsistent {
                reason: None,
                can_open,
                can_recover: false,
                handled: false,
            });
        }
        Ok(ProjectDataConsistency::Consistent)
    }
    fn inspect_project_data_generation(
        &mut self,
        _: &ProjectContext,
        _: &ProjectContext,
        _: Option<&str>,
    ) -> Result<Option<(ProjectDataCompatibility, ProjectDataConsistency)>, String> {
        self.calls.push("generation-inspect");
        if self.fail == Some("generation-inspect") {
            return Err("generation inspection failure".into());
        }
        Ok(Some(self.generation_result.clone().unwrap_or((
            ProjectDataCompatibility::Compatible,
            ProjectDataConsistency::Consistent,
        ))))
    }
    fn open_project_data(
        &mut self,
        root: &ProjectContext,
        data: &ProjectContext,
        version: Option<&str>,
    ) -> Result<(), String> {
        self.calls.push("activate");
        self.opened
            .push((root.clone(), data.clone(), version.map(str::to_owned)));
        let candidate = fs::read_to_string(data.application_directory().join("data"))
            .map_err(|e| e.to_string())?;
        if self.fail == Some("activate") {
            return Err("activation failure".into());
        }
        self.active = if self.converted {
            format!("converted:{candidate}")
        } else {
            candidate
        };
        Ok(())
    }
    fn save_project_data(
        &mut self,
        _: &ProjectContext,
        _: &str,
    ) -> Result<ApplicationSaveResult, String> {
        panic!("Open must not Save")
    }
    fn save_project_data_as(
        &mut self,
        _: Option<&ProjectContext>,
        destination: &ProjectContext,
        _: &str,
    ) -> Result<ApplicationSaveResult, String> {
        assert!(self.rescue_enabled, "Open must not Save As");
        self.calls.push("save-as");
        if self.fail == Some("save-as") {
            return Err("rescue failure".into());
        }
        fs::create_dir_all(destination.application_directory()).map_err(|e| e.to_string())?;
        fs::write(
            destination.application_directory().join("data"),
            &self.active,
        )
        .map_err(|e| e.to_string())?;
        Ok(ApplicationSaveResult {
            data_version: Some("rescue-v1".into()),
        })
    }
}

/// Open a real initial project and inject an unsaved Application edit.
fn old(f: &Fixture) -> (ProjectController, App, ProjectContext) {
    let context = f.context("old");
    legacy(&context, "old", Some("old-v"));
    let mut app = App::default();
    let mut controller = ProjectController::new(APP_ID, "Open test");
    assert_eq!(
        controller.open(context.clone(), &mut app, false),
        ProjectCommandResult::Completed
    );
    app.active = "unsaved-edit".into();
    controller.session.as_mut().unwrap().dirty = ProjectDirtyState {
        metadata: true,
        framework: true,
        application: true,
    };
    app.calls.clear();
    app.opened.clear();
    (controller, app, context)
}

/// Compare actual old Framework state, not just its Root.
fn unchanged(c: &ProjectController, a: &App, old: &ProjectContext, dirty: ProjectDirtyState) {
    assert_eq!(c.session.as_ref().unwrap().context(), Some(old));
    assert_eq!(c.session.as_ref().unwrap().dirty, dirty);
    assert_eq!(
        c.session.as_ref().unwrap().current_save_id.as_deref(),
        Some("save-1")
    );
    assert_eq!(
        c.project_file.as_ref(),
        Some(&metadata("old", Some("old-v")))
    );
    assert_eq!(c.framework_settings, settings("old"));
    assert_eq!(c.resource_registry, settings("old").to_registry().unwrap());
    assert_eq!(a.active, "unsaved-edit");
    assert_eq!(
        fs::read_to_string(old.application_directory().join("data")).unwrap(),
        "old"
    );
}

/// UT-SPEC-02-001/01: each owner independently requires confirmation; Close uses the same gate.
#[test]
fn sr_ut_02_001_01_each_dirty_owner() {
    let f = Fixture::new();
    let (mut c, mut a, old) = old(&f);
    let new = f.context("new");
    legacy(&new, "new", None);
    for dirty in [
        ProjectDirtyState {
            metadata: true,
            ..Default::default()
        },
        ProjectDirtyState {
            framework: true,
            ..Default::default()
        },
        ProjectDirtyState {
            application: true,
            ..Default::default()
        },
    ] {
        c.session.as_mut().unwrap().dirty = dirty;
        for target in [&new, &old] {
            assert_eq!(
                c.open((*target).clone(), &mut a, false),
                ProjectCommandResult::NeedsDirtyConfirmation
            );
            unchanged(&c, &a, &old, dirty);
            assert!(a.opened.is_empty());
        }
        assert_eq!(c.close(false), ProjectCommandResult::NeedsDirtyConfirmation);
        unchanged(&c, &a, &old, dirty);
    }
}

/// UT-SPEC-02-001/02: clean immediate Open and version Some/None.
#[test]
fn sr_ut_02_001_02_clean_open() {
    for version in [None, Some("new-v")] {
        let f = Fixture::new();
        let (mut c, mut a, _) = old(&f);
        c.session.as_mut().unwrap().dirty = Default::default();
        a.active = "old".into();
        let new = f.context("new");
        legacy(&new, "new", version);
        assert_eq!(
            c.open(new.clone(), &mut a, false),
            ProjectCommandResult::Completed
        );
        assert_eq!(a.calls, ["inspect", "consistency", "activate"]);
        assert_eq!(
            a.opened,
            [(new.clone(), new.clone(), version.map(str::to_owned))]
        );
        assert_eq!(a.active, "new");
        assert_eq!(c.session.as_ref().unwrap().context(), Some(&new));
        assert_eq!(c.resource_registry, settings("new").to_registry().unwrap());
        assert!(!c.has_unsaved_changes());
    }
}

/// UT-SPEC-02-001/03: same-root reopen discards unsaved edit only on success.
#[test]
fn sr_ut_02_001_03_same_root() {
    let f = Fixture::new();
    let (mut c, mut a, old) = old(&f);
    assert_eq!(
        c.open(old.clone(), &mut a, true),
        ProjectCommandResult::Completed
    );
    assert_eq!(a.active, "old");
    assert_eq!(a.opened, [(old.clone(), old.clone(), Some("old-v".into()))]);
    assert_eq!(a.calls, ["inspect", "consistency", "activate"]);
    assert!(!c.has_unsaved_changes());
}

/// UT-SPEC-02-001/04: failed legacy inspection or activation retains all old state.
#[test]
fn sr_ut_02_001_04_failed_open() {
    for failure in ["inspect", "consistency", "activate"] {
        let f = Fixture::new();
        let (mut c, mut a, old) = old(&f);
        let dirty = c.session.as_ref().unwrap().dirty;
        let new = f.context("new");
        legacy(&new, "new", None);
        a.fail = Some(failure);
        assert!(matches!(
            c.open(new.clone(), &mut a, true),
            ProjectCommandResult::Failed(_)
        ));
        unchanged(&c, &a, &old, dirty);
        assert_eq!(a.opened.len(), if failure == "activate" { 1 } else { 0 });
        assert_eq!(
            fs::read_to_string(new.application_directory().join("data")).unwrap(),
            "new"
        );
    }
}

/// UT-SPEC-02-001/05: invalid candidate registry fails before Application activation.
#[test]
fn sr_ut_02_001_05_framework_failure() {
    let f = Fixture::new();
    let (mut c, mut a, old) = old(&f);
    let dirty = c.session.as_ref().unwrap().dirty;
    let new = f.context("new");
    legacy(&new, "new", None);
    let mut invalid = settings("new");
    invalid.resources.push(invalid.resources[0].clone());
    fs::write(new.framework_settings_path(), invalid.to_toml().unwrap()).unwrap();
    assert!(matches!(
        c.open(new, &mut a, true),
        ProjectCommandResult::Failed(_)
    ));
    assert!(a.opened.is_empty());
    unchanged(&c, &a, &old, dirty);
}

/// UT-SPEC-02-001/06: pending decision, declined confirmation, then authorized conversion.
#[test]
fn sr_ut_02_001_06_decision() {
    let f = Fixture::new();
    let (mut c, mut a, old) = old(&f);
    let dirty = c.session.as_ref().unwrap().dirty;
    let new = f.context("new");
    legacy(&new, "new", Some("v1"));
    a.converted = true;
    let result = match c.open(new.clone(), &mut a, true) {
        ProjectCommandResult::NeedsOpenDecision(r) => r,
        other => panic!("expected decision, got {other:?}"),
    };
    unchanged(&c, &a, &old, dirty);
    assert!(a.opened.is_empty());
    assert_eq!(
        c.accept_open(new.clone(), result, &mut a, false),
        ProjectCommandResult::NeedsDirtyConfirmation
    );
    unchanged(&c, &a, &old, dirty);
    assert!(a.opened.is_empty());
    // Retry the existing Open operation rather than reusing a rejected candidate.
    let result = match c.open(new.clone(), &mut a, true) {
        ProjectCommandResult::NeedsOpenDecision(r) => r,
        other => panic!("expected decision, got {other:?}"),
    };
    assert_eq!(
        c.accept_open(new.clone(), result, &mut a, true),
        ProjectCommandResult::Completed
    );
    assert_eq!(a.active, "converted:new");
    assert_eq!(a.opened, [(new.clone(), new.clone(), Some("v1".into()))]);
    assert!(c.session.as_ref().unwrap().dirty.application);
    assert_eq!(
        fs::read_to_string(new.application_directory().join("data")).unwrap(),
        "new"
    );
}

/// UT-SPEC-02-001/07: incompatible data cannot be accepted even with confirmation.
#[test]
fn sr_ut_02_001_07_incompatible() {
    let f = Fixture::new();
    let (mut c, mut a, old) = old(&f);
    let dirty = c.session.as_ref().unwrap().dirty;
    let new = f.context("new");
    legacy(&new, "new", None);
    a.incompatible = true;
    let result = match c.open(new.clone(), &mut a, true) {
        ProjectCommandResult::NeedsOpenDecision(r) => r,
        other => panic!("expected decision, got {other:?}"),
    };
    assert!(matches!(
        c.accept_open(new, result, &mut a, true),
        ProjectCommandResult::Failed(_)
    ));
    assert!(a.opened.is_empty());
    unchanged(&c, &a, &old, dirty);
}

/// UT-SPEC-02-001/08: generation direct/decision Open loads the validated generation.
#[test]
fn sr_ut_02_001_08_generation_context() {
    for pending in [false, true] {
        let f = Fixture::new();
        let (mut c, mut a, old) = old(&f);
        let dirty = c.session.as_ref().unwrap().dirty;
        let new = f.context("new");
        let data = generation(&new, pending);
        let outcome = c.open(new.clone(), &mut a, true);
        if pending {
            let ProjectCommandResult::NeedsOpenDecision(result) = outcome else {
                panic!("expected decision");
            };
            unchanged(&c, &a, &old, dirty);
            assert!(a.opened.is_empty());
            assert_eq!(
                c.accept_open(new.clone(), result, &mut a, true),
                ProjectCommandResult::Completed
            );
        } else {
            assert_eq!(outcome, ProjectCommandResult::Completed);
        }
        assert_eq!(a.calls, ["generation-inspect", "activate"]);
        assert_eq!(
            a.opened,
            [(new.clone(), data.clone(), Some("gen-v1".into()))]
        );
        assert_eq!(a.active, "generation");
        assert_eq!(c.session.as_ref().unwrap().context(), Some(&new));
        assert_eq!(
            fs::read_to_string(data.application_directory().join("data")).unwrap(),
            "generation"
        );
        assert_eq!(
            fs::read_to_string(new.application_directory().join("data")).unwrap(),
            "stale-legacy"
        );
    }
}

/// UT-SPEC-02-001/09: generation inspection/activation failure is non-destructive.
#[test]
fn sr_ut_02_001_09_generation_failure() {
    for failure in ["generation-inspect", "activate"] {
        let f = Fixture::new();
        let (mut c, mut a, old) = old(&f);
        let dirty = c.session.as_ref().unwrap().dirty;
        let new = f.context("new");
        let data = generation(&new, false);
        a.fail = Some(failure);
        assert!(matches!(
            c.open(new, &mut a, true),
            ProjectCommandResult::Failed(_)
        ));
        assert_eq!(a.opened.len(), if failure == "activate" { 1 } else { 0 });
        unchanged(&c, &a, &old, dirty);
        assert_eq!(
            fs::read_to_string(data.application_directory().join("data")).unwrap(),
            "generation"
        );
    }
}

/// UT-SPEC-02-001/10: modified generation after inspection cannot activate.
#[test]
fn sr_ut_02_001_10_generation_stale_candidate() {
    let f = Fixture::new();
    let (mut c, mut a, old) = old(&f);
    let dirty = c.session.as_ref().unwrap().dirty;
    let new = f.context("new");
    let data = generation(&new, true);
    let ProjectCommandResult::NeedsOpenDecision(result) = c.open(new.clone(), &mut a, true) else {
        panic!("expected decision");
    };
    fs::write(data.application_directory().join("data"), "external change").unwrap();
    assert!(matches!(
        c.accept_open(new, result, &mut a, true),
        ProjectCommandResult::Failed(_)
    ));
    assert!(a.opened.is_empty());
    unchanged(&c, &a, &old, dirty);
    assert_eq!(
        fs::read_to_string(data.application_directory().join("data")).unwrap(),
        "external change"
    );
}

/// UT-SPEC-02-001/11: accepted legacy/generation decision can still fail activation.
#[test]
fn sr_ut_02_001_11_decision_activation_failure() {
    for is_generation in [false, true] {
        let f = Fixture::new();
        let (mut c, mut a, old) = old(&f);
        let dirty = c.session.as_ref().unwrap().dirty;
        let new = f.context("new");
        if is_generation {
            generation(&new, true);
        } else {
            legacy(&new, "new", None);
            a.converted = true;
        }
        let ProjectCommandResult::NeedsOpenDecision(result) = c.open(new.clone(), &mut a, true)
        else {
            panic!("expected decision");
        };
        assert!(a.opened.is_empty());
        a.fail = Some("activate");
        assert!(matches!(
            c.accept_open(new, result, &mut a, true),
            ProjectCommandResult::Failed(_)
        ));
        assert_eq!(a.opened.len(), 1);
        unchanged(&c, &a, &old, dirty);
    }
}

/// UT-SPEC-02-001/12: missing Root Open failure retains edits; restored Root reopens normally.
#[test]
fn sr_ut_02_001_12_missing_root_reopen() {
    let f = Fixture::new();
    let (mut c, mut a, old) = old(&f);
    let dirty = c.session.as_ref().unwrap().dirty;
    let moved = f.0.join("disconnected");
    fs::rename(old.root(), &moved).unwrap();
    assert!(matches!(
        c.open(old.clone(), &mut a, true),
        ProjectCommandResult::Failed(_)
    ));
    assert!(a.opened.is_empty());
    assert_eq!(c.session.as_ref().unwrap().context(), Some(&old));
    assert_eq!(a.active, "unsaved-edit");
    assert_eq!(c.session.as_ref().unwrap().dirty, dirty);
    fs::rename(&moved, old.root()).unwrap();
    unchanged(&c, &a, &old, dirty);
    assert_eq!(
        c.open(old.clone(), &mut a, true),
        ProjectCommandResult::Completed
    );
    assert_eq!(a.active, "old");
    assert!(!c.has_unsaved_changes());
}

/// UT-SPEC-02-001/13: first Open must not create a session when activation fails.
#[test]
fn sr_ut_02_001_13_first_open_failure() {
    let f = Fixture::new();
    let new = f.context("new");
    legacy(&new, "new", None);
    let mut c = ProjectController::new(APP_ID, "Open test");
    let mut a = App {
        fail: Some("activate"),
        ..Default::default()
    };
    assert!(matches!(
        c.open(new, &mut a, false),
        ProjectCommandResult::Failed(_)
    ));
    assert_eq!(a.opened.len(), 1);
    assert!(a.active.is_empty());
    assert!(!c.is_open());
    assert!(c.project_file.is_none());
    assert!(c.resource_registry.entries().is_empty());
}

/// UT-SPEC-02-001/14: inconsistent data with and without permission to continue.
#[test]
fn sr_ut_02_001_14_inconsistent_data() {
    for can_open in [false, true] {
        let f = Fixture::new();
        let (mut c, mut a, old) = old(&f);
        let dirty = c.session.as_ref().unwrap().dirty;
        let new = f.context("new");
        legacy(&new, "new", None);
        a.inconsistent = Some(can_open);
        let ProjectCommandResult::NeedsOpenDecision(result) = c.open(new.clone(), &mut a, true)
        else {
            panic!("expected decision");
        };
        unchanged(&c, &a, &old, dirty);
        assert!(a.opened.is_empty());
        let outcome = c.accept_open(new.clone(), result, &mut a, true);
        if can_open {
            assert_eq!(outcome, ProjectCommandResult::Completed);
            assert_eq!(a.active, "new");
            assert_eq!(a.opened.len(), 1);
            assert_eq!(c.session.as_ref().unwrap().context(), Some(&new));
        } else {
            assert!(matches!(outcome, ProjectCommandResult::Failed(_)));
            unchanged(&c, &a, &old, dirty);
            assert!(a.opened.is_empty());
        }
    }
}

/// UT-SPEC-02-001/15: a non-directory Root is unusable, not an empty project.
#[test]
fn sr_ut_02_001_15_non_directory_root() {
    let f = Fixture::new();
    let (mut c, mut a, old) = old(&f);
    let dirty = c.session.as_ref().unwrap().dirty;
    let moved = f.0.join("original");
    fs::rename(old.root(), &moved).unwrap();
    fs::write(old.root(), "not a project directory").unwrap();
    assert!(matches!(
        c.open(old.clone(), &mut a, true),
        ProjectCommandResult::Failed(_)
    ));
    assert!(a.opened.is_empty());
    assert_eq!(c.session.as_ref().unwrap().context(), Some(&old));
    assert_eq!(c.session.as_ref().unwrap().dirty, dirty);
    assert_eq!(a.active, "unsaved-edit");
    fs::remove_file(old.root()).unwrap();
    fs::rename(&moved, old.root()).unwrap();
    unchanged(&c, &a, &old, dirty);
}

/// UT-SPEC-02-001/16; IT-SPEC-002 (controller boundary only).
/// Fully recoverable in-memory data can be rescued even without the old Root.
/// No Resource is registered, so no missing-content consent is needed.
#[test]
fn sr_ut_02_001_16_complete_rescue_without_root() {
    for fail in [true, false] {
        let f = Fixture::new();
        let old = f.context("old");
        legacy(&old, "old", Some("old-v"));
        let mut empty = settings("old");
        empty.resources.clear();
        fs::write(old.framework_settings_path(), empty.to_toml().unwrap()).unwrap();
        let mut c = ProjectController::new(APP_ID, "Open test");
        let mut a = App::default();
        assert_eq!(
            c.open(old.clone(), &mut a, false),
            ProjectCommandResult::Completed
        );
        a.active = "unsaved-edit".into();
        c.session.as_mut().unwrap().dirty = ProjectDirtyState {
            metadata: true,
            framework: true,
            application: true,
        };
        let session_before = c.session.clone();
        let metadata_before = c.project_file.clone();
        let settings_before = c.framework_settings.clone();
        let registry_before = c.resource_registry.clone();
        let original_metadata = fs::read(old.project_file_path()).unwrap();
        let original_settings = fs::read(old.framework_settings_path()).unwrap();
        let moved = f.0.join("disconnected");
        fs::rename(old.root(), &moved).unwrap();
        let new = f.context("rescue");
        a.calls.clear();
        a.rescue_enabled = true;
        if fail {
            a.fail = Some("save-as");
        }
        let outcome = c.save_as(new.clone(), "rescued", &mut a, "rescue-save", "now");
        assert_eq!(a.calls, ["save-as"]);
        assert_eq!(a.active, "unsaved-edit");
        assert_eq!(
            fs::read(moved.join("project.toml")).unwrap(),
            original_metadata
        );
        assert_eq!(
            fs::read(moved.join("framework/framework_settings.toml")).unwrap(),
            original_settings
        );
        assert_eq!(
            fs::read_to_string(moved.join("application/data")).unwrap(),
            "old"
        );
        if fail {
            assert!(matches!(outcome, ProjectCommandResult::Failed(_)));
            assert_eq!(c.session, session_before);
            assert_eq!(c.project_file, metadata_before);
            assert_eq!(c.framework_settings, settings_before);
            assert_eq!(c.resource_registry, registry_before);
            assert!(!new.project_file_path().exists());
        } else {
            assert_eq!(outcome, ProjectCommandResult::Completed);
            assert_eq!(c.session.as_ref().unwrap().context(), Some(&new));
            assert!(!c.has_unsaved_changes());
            assert_eq!(
                fs::read_to_string(new.application_directory().join("data")).unwrap(),
                "unsaved-edit"
            );
            assert_eq!(
                c.open(new.clone(), &mut a, false),
                ProjectCommandResult::Completed
            );
            assert_eq!(a.active, "unsaved-edit");
            assert_eq!(
                c.project_file.as_ref().unwrap().project.save_id,
                "rescue-save"
            );
            assert_eq!(
                c.project_file
                    .as_ref()
                    .unwrap()
                    .application
                    .data_version
                    .as_deref(),
                Some("rescue-v1")
            );
        }
    }
}

/// UT-SPEC-02-001/17: an altered candidate must not consume the old project.
#[test]
fn sr_ut_02_001_17_candidate_mismatch() {
    for change_context in [false, true] {
        let f = Fixture::new();
        let (mut c, mut a, old) = old(&f);
        let dirty = c.session.as_ref().unwrap().dirty;
        let target = f.context("target");
        legacy(&target, "target", None);
        a.converted = true;
        let ProjectCommandResult::NeedsOpenDecision(result) = c.open(target.clone(), &mut a, true)
        else {
            panic!("expected decision");
        };
        let mut altered = result.clone();
        let requested = if change_context {
            old.clone()
        } else {
            altered.project_file.project.name = "altered".into();
            target.clone()
        };
        assert!(matches!(
            c.accept_open(requested, altered, &mut a, true),
            ProjectCommandResult::Failed(message) if message.contains("does not match inspection")
        ));
        assert!(matches!(
            c.accept_open(target, result, &mut a, true),
            ProjectCommandResult::Failed(message) if message.contains("requires controller inspection")
        ));
        assert!(a.opened.is_empty());
        unchanged(&c, &a, &old, dirty);
    }
}

/// UT-SPEC-02-001/18: legacy metadata changes or disappears during the decision.
#[test]
fn sr_ut_02_001_18_legacy_metadata_changed() {
    for remove in [false, true] {
        let f = Fixture::new();
        let (mut c, mut a, old) = old(&f);
        let dirty = c.session.as_ref().unwrap().dirty;
        let target = f.context("target");
        legacy(&target, "target", None);
        a.converted = true;
        let ProjectCommandResult::NeedsOpenDecision(result) = c.open(target.clone(), &mut a, true)
        else {
            panic!("expected decision");
        };
        if remove {
            fs::remove_file(target.project_file_path()).unwrap();
        } else {
            fs::write(
                target.project_file_path(),
                metadata("modified", None).to_toml().unwrap(),
            )
            .unwrap();
        }
        assert!(matches!(
            c.accept_open(target, result, &mut a, true),
            ProjectCommandResult::Failed(message) if message.contains("metadata changed or became unreadable")
        ));
        assert!(a.opened.is_empty());
        unchanged(&c, &a, &old, dirty);
    }
}

/// UT-SPEC-02-001/19: a different committed generation must be rejected even
/// if its metadata, Framework settings and Application bytes are identical.
#[test]
fn sr_ut_02_001_19_generation_identity_changed() {
    let f = Fixture::new();
    let (mut c, mut a, old) = old(&f);
    let dirty = c.session.as_ref().unwrap().dirty;
    let target = f.context("target");
    let original = generation(&target, true);
    let ProjectCommandResult::NeedsOpenDecision(result) = c.open(target.clone(), &mut a, true)
    else {
        panic!("expected decision");
    };
    let stage = begin_generation(&target, "replacement").unwrap();
    fs::create_dir_all(stage.join("application")).unwrap();
    for relative in [
        "project.toml",
        "framework_settings.toml",
        "application/data",
    ] {
        fs::copy(original.root().join(relative), stage.join(relative)).unwrap();
    }
    validate_and_commit_generation(&target, "replacement", APP_ID, "save-1", |_| Ok(())).unwrap();
    assert!(matches!(
        c.accept_open(target, result, &mut a, true),
        ProjectCommandResult::Failed(message) if message.contains("generation changed since inspection")
    ));
    assert!(a.opened.is_empty());
    unchanged(&c, &a, &old, dirty);
}

/// UT-SPEC-02-001/20: a missing or malformed commit pointer cannot authorize
/// activation after an already inspected generation is awaiting acceptance.
#[test]
fn sr_ut_02_001_20_storage_format_changed() {
    for remove in [false, true] {
        let f = Fixture::new();
        let (mut c, mut a, old) = old(&f);
        let dirty = c.session.as_ref().unwrap().dirty;
        let target = f.context("target");
        generation(&target, true);
        let ProjectCommandResult::NeedsOpenDecision(result) = c.open(target.clone(), &mut a, true)
        else {
            panic!("expected decision");
        };
        if remove {
            fs::remove_file(committed_path(&target)).unwrap();
        } else {
            fs::write(committed_path(&target), "invalid = [").unwrap();
        }
        let outcome = c.accept_open(target, result, &mut a, true);
        if remove {
            assert!(matches!(
                outcome,
                ProjectCommandResult::Failed(message) if message.contains("storage format changed")
            ));
        } else {
            assert!(matches!(
                outcome,
                ProjectCommandResult::Failed(message) if message.contains("InvalidCommit")
            ));
        }
        assert!(a.opened.is_empty());
        unchanged(&c, &a, &old, dirty);
    }
}

/// UT-SPEC-02-001/21: only compatible and consistent generations may be opened.
#[test]
fn sr_ut_02_001_21_generation_rejects_unclean_application() {
    let cases = [
        (
            ProjectDataCompatibility::Incompatible {
                reason: None,
                handled: false,
            },
            ProjectDataConsistency::Consistent,
        ),
        (
            ProjectDataCompatibility::Converted {
                reason: None,
                handled: false,
            },
            ProjectDataConsistency::Consistent,
        ),
        (
            ProjectDataCompatibility::Compatible,
            ProjectDataConsistency::Inconsistent {
                reason: None,
                can_open: true,
                can_recover: false,
                handled: false,
            },
        ),
        (
            ProjectDataCompatibility::Compatible,
            ProjectDataConsistency::Inconsistent {
                reason: None,
                can_open: false,
                can_recover: false,
                handled: false,
            },
        ),
    ];
    for result in cases {
        let f = Fixture::new();
        let (mut c, mut a, old) = old(&f);
        let dirty = c.session.as_ref().unwrap().dirty;
        let target = f.context("target");
        let committed = generation(&target, false);
        let files = [
            old.project_file_path(),
            old.framework_settings_path(),
            old.application_directory().join("data"),
            target.project_file_path(),
            target.framework_settings_path(),
            target.application_directory().join("data"),
            committed.root().join("project.toml"),
            committed.root().join("framework_settings.toml"),
            committed.root().join("application/data"),
            committed_path(&target),
        ];
        let before = files.each_ref().map(|path| fs::read(path).unwrap());
        a.generation_result = Some(result);
        assert!(matches!(
            c.open(target, &mut a, true),
            ProjectCommandResult::Failed(message) if message.contains("generation application must be compatible and consistent")
        ));
        assert_eq!(a.calls, ["generation-inspect"]);
        assert!(a.opened.is_empty());
        unchanged(&c, &a, &old, dirty);
        assert_eq!(files.each_ref().map(|path| fs::read(path).unwrap()), before);
    }
}
