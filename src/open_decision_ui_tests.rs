//! OPEN-UI-UT-01..22 and COV-001..006: test the real Open decision dialog.
//! Tests use isolated subprocesses so changing the process-wide locale cannot
//! affect other crate tests. Only disposable test Projects are written.

use super::*;
use crate::{
    application_event::ApplicationEvent,
    framework_settings::{FrameworkSettings, StoredResourceEntry, StoredResourceScope},
    project::{
        ApplicationMetadata, PROJECT_FORMAT_VERSION, ProjectContext, ProjectFile, ProjectMetadata,
    },
    project_adapter::ApplicationProjectAdapter,
    project_controller::{ProjectCommandResult, ProjectController},
    project_event::{ProjectEvent, ProjectEventKind},
    project_open::{
        FrameworkSettingsOpen as F, PendingResourceOperationOpen as J, ProjectOpenResult,
    },
    project_resource::{
        ProjectDataCompatibility as C, ProjectDataConsistency as S, ProjectDirtyState,
    },
    project_save::ApplicationSaveResult,
    project_save_generation::{begin_generation, generation_path, validate_and_commit_generation},
    resource_journal::{
        ResourceOperationJournal, StoredApplicationJournalData, StoredExecutionRoute,
        StoredOperationKind,
    },
};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

const APP_ID: &str = "org.test.open-decision-ui";
const CHILD: &str = "WFIDE_OPEN_UI_TEST_CHILD";
const LOCALE: &str = "WFIDE_OPEN_UI_TEST_LOCALE";
const ROOT: &str = "WFIDE_OPEN_UI_TEST_ROOT";
const PROJECT_ID: &str = "project-save-id-81e4";
const SETTINGS_ID: &str = "framework-save-id-9bd2";
const OPERATION_ID: &str = "operation-417c";
const PAYLOAD_SECRET: &str = "journal-private-payload-43aa";

/// A unique disposable directory, removed on drop even after failed assertions.
struct Scratch(PathBuf);

impl Scratch {
    fn under(base: &Path) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = base.join(format!(
            "wfide-open-ui-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&path).expect("isolated test directory");
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Independent expected display values from the approved design, not the
/// production localization lookup or reason selection logic.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Language {
    En,
    Ja,
}

impl Language {
    fn locale(self) -> &'static str {
        match self {
            Self::En => "en-US",
            Self::Ja => "ja-JP",
        }
    }

    fn choose(self, en: &'static str, ja: &'static str) -> &'static str {
        match self {
            Self::En => en,
            Self::Ja => ja,
        }
    }

    fn reasons(self) -> [&'static str; 8] {
        match self {
            Self::En => [
                "Framework settings file is missing.",
                "Framework settings file is invalid.",
                "Framework settings Save ID does not match the Project Save ID.",
                "Application data conversion was reported.",
                "Application data is incompatible.",
                "Application data is inconsistent.",
                "A resource operation is pending.",
                "The resource operation journal is invalid.",
            ],
            Self::Ja => [
                "Framework設定ファイルが見つかりません。",
                "Framework設定ファイルの内容に異常があります。",
                "Framework設定のSave IDが一致しません。",
                "Application dataの変換が報告されました。",
                "Application dataに互換性がありません。",
                "Application dataに不整合があります。",
                "未完了のResource操作があります。",
                "Resource操作記録に異常があります。",
            ],
        }
    }

    fn defaults(self) -> &'static str {
        self.choose(
            "If you continue, recovery defaults will be used for Framework settings.",
            "続行する場合はFramework設定に復旧用の既定値を使用します。",
        )
    }

    fn denied(self) -> &'static str {
        self.choose(
            "This project cannot be opened.",
            "このProjectを開くことはできません。",
        )
    }

    fn title(self) -> &'static str {
        self.choose("Project requires attention", "プロジェクトの確認が必要です")
    }

    fn target(self) -> &'static str {
        self.choose("Project to open", "開く対象")
    }

    fn proceed(self) -> &'static str {
        self.choose("Continue opening", "続行して開く")
    }

    fn cancel(self) -> &'static str {
        self.choose("Cancel", "キャンセル")
    }

    fn details(self) -> &'static str {
        self.choose("Details", "詳細情報")
    }

    fn kind(self, kind: StoredOperationKind) -> &'static str {
        use StoredOperationKind::*;
        match kind {
            Import => self.choose("Import", "インポート"),
            Export => self.choose("Export", "エクスポート"),
            Rename => self.choose("Rename", "名前変更"),
            Move => self.choose("Move", "移動"),
            Delete => self.choose("Delete", "削除"),
            Replace => self.choose("Replace", "置換"),
        }
    }
}

/// Run one numbered case in separate processes, one for each requested locale.
/// Config environment variables belong to the child process only. Assert that
/// the exact test ran, since the Rust harness accepts a filter matching nothing.
fn isolated(name: &str, languages: &[Language], body: impl Fn(Language)) {
    if std::env::var(CHILD).ok().as_deref() == Some(name) {
        let locale = std::env::var(LOCALE).expect("child locale");
        let language = languages
            .iter()
            .copied()
            .find(|value| value.locale() == locale)
            .expect("requested language");
        localization::init(&localization::LocalizationConfig::default());
        localization::set_locale(language.locale()).unwrap();
        body(language);
        return;
    }
    let scratch = Scratch::under(&std::env::temp_dir());
    let mut failures = Vec::new();
    for &language in languages {
        let config = scratch.0.join(language.locale());
        fs::create_dir(&config).unwrap();
        let output = Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg(format!("open_decision_ui_tests::{name}"))
            .args(["--nocapture", "--test-threads=1"])
            .env(CHILD, name)
            .env(LOCALE, language.locale())
            .env(ROOT, &config)
            .env("APPDATA", &config)
            .env("HOME", &config)
            .env("XDG_CONFIG_HOME", &config)
            .output()
            .expect("run isolated UI test");
        let stdout = String::from_utf8_lossy(&output.stdout);
        if !output.status.success() || !stdout.contains("running 1 test") {
            failures.push(format!(
                "{name} {}: {}\n{}\n{}",
                language.locale(),
                output.status,
                stdout,
                String::from_utf8_lossy(&output.stderr),
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

macro_rules! ui_test {
    ($name:ident, $languages:expr, |$language:ident| $body:block) => {
        #[test]
        fn $name() {
            isolated(stringify!($name), $languages, |$language| $body);
        }
    };
}

/// Real saved metadata and settings with distinct persisted identities.
fn metadata(name: &str) -> ProjectFile {
    ProjectFile {
        project: ProjectMetadata {
            format_version: PROJECT_FORMAT_VERSION,
            name: name.into(),
            description: None,
            language: "en-US".into(),
            save_id: PROJECT_ID.into(),
            saved_at: "now".into(),
        },
        application: ApplicationMetadata {
            id: APP_ID.into(),
            name: "Open decision test".into(),
            description: None,
            language: "en-US".into(),
            data_version: Some("test-v1".into()),
        },
    }
}

fn settings(name: &str) -> FrameworkSettings {
    FrameworkSettings {
        save_id: Some(PROJECT_ID.into()),
        resources: vec![StoredResourceEntry {
            resource_id: format!("registry-{name}"),
            scope: StoredResourceScope::Project,
            path: PathBuf::from(format!("{name}.urdf")),
        }],
        ..Default::default()
    }
}

fn legacy(context: &ProjectContext, name: &str, payload: &str) {
    fs::create_dir_all(context.framework_directory()).unwrap();
    fs::create_dir_all(context.application_directory()).unwrap();
    fs::create_dir_all(context.resource_root()).unwrap();
    fs::write(
        context.project_file_path(),
        metadata(name).to_toml().unwrap(),
    )
    .unwrap();
    fs::write(
        context.framework_settings_path(),
        settings(name).to_toml().unwrap(),
    )
    .unwrap();
    fs::write(context.application_directory().join("data"), payload).unwrap();
}

/// Create an independent result only for display tests; never activate it.
fn result() -> ProjectOpenResult {
    ProjectOpenResult {
        project_file: metadata("Project-B"),
        framework_settings: F::Loaded(settings("Project-B")),
        application_compatibility: C::Compatible,
        application_consistency: S::Consistent,
        pending_resource_operation: J::None,
    }
}

fn journal(kind: StoredOperationKind) -> ResourceOperationJournal {
    ResourceOperationJournal {
        format_version: 1,
        operation_id: OPERATION_ID.into(),
        kind,
        execution_route: StoredExecutionRoute::Application,
        items: vec![],
        application: Some(StoredApplicationJournalData {
            format: PAYLOAD_SECRET.into(),
            data: PAYLOAD_SECRET.as_bytes().to_vec(),
        }),
    }
}

fn converted(reason: Option<String>, handled: bool) -> C {
    C::Converted { reason, handled }
}

fn incompatible(reason: Option<String>, handled: bool) -> C {
    C::Incompatible { reason, handled }
}

fn inconsistent(reason: Option<String>, can_open: bool, can_recover: bool, handled: bool) -> S {
    S::Inconsistent {
        reason,
        can_open,
        can_recover,
        handled,
    }
}

fn mismatch() -> F {
    F::SaveIdMismatch {
        project_save_id: PROJECT_ID.into(),
        framework_save_id: SETTINGS_ID.into(),
    }
}

/// Application inspection is read-only; activation commits only on success.
/// All calls are observed independently of the host's own event dispatch.
struct AdapterState {
    active: String,
    compatibility: C,
    consistency: S,
    calls: Vec<&'static str>,
    opened: Vec<(ProjectContext, ProjectContext, Option<String>)>,
    fail_inspect: bool,
    fail_open: bool,
}

impl Default for AdapterState {
    fn default() -> Self {
        Self {
            active: String::new(),
            compatibility: C::Compatible,
            consistency: S::Consistent,
            calls: vec![],
            opened: vec![],
            fail_inspect: false,
            fail_open: false,
        }
    }
}

struct Adapter(Rc<RefCell<AdapterState>>);

impl ApplicationProjectAdapter for Adapter {
    type Error = String;

    fn initialize_project(&mut self, _: &ProjectContext) -> Result<(), String> {
        Ok(())
    }

    fn inspect_project_data(&mut self, _: &ProjectContext, _: Option<&str>) -> Result<C, String> {
        let mut state = self.0.borrow_mut();
        state.calls.push("inspect");
        if state.fail_inspect {
            return Err("fixture inspection failure".into());
        }
        Ok(state.compatibility.clone())
    }

    fn check_project_consistency(&mut self, _: &ProjectContext) -> Result<S, String> {
        let mut state = self.0.borrow_mut();
        state.calls.push("consistency");
        Ok(state.consistency.clone())
    }

    fn inspect_project_data_generation(
        &mut self,
        _: &ProjectContext,
        _: &ProjectContext,
        _: Option<&str>,
    ) -> Result<Option<(C, S)>, String> {
        let mut state = self.0.borrow_mut();
        state.calls.push("generation-inspect");
        Ok(Some((
            state.compatibility.clone(),
            state.consistency.clone(),
        )))
    }

    fn open_project_data(
        &mut self,
        root: &ProjectContext,
        data: &ProjectContext,
        version: Option<&str>,
    ) -> Result<(), String> {
        let mut state = self.0.borrow_mut();
        state.calls.push("activate");
        state
            .opened
            .push((root.clone(), data.clone(), version.map(str::to_owned)));
        if state.fail_open {
            return Err("fixture activation failure".into());
        }
        state.active = fs::read_to_string(data.application_directory().join("data"))
            .map_err(|error| error.to_string())?;
        Ok(())
    }

    fn save_project_data(
        &mut self,
        _: &ProjectContext,
        _: &str,
    ) -> Result<ApplicationSaveResult, String> {
        panic!("Open decision must not save")
    }

    fn save_project_data_as(
        &mut self,
        _: Option<&ProjectContext>,
        _: &ProjectContext,
        _: &str,
    ) -> Result<ApplicationSaveResult, String> {
        panic!("Open decision must not save as")
    }
}

/// State comparison excludes injected failure flags and observation counters.
#[derive(Debug, PartialEq)]
struct Snapshot {
    session: Option<project_lifecycle::ProjectSession>,
    metadata: Option<ProjectFile>,
    settings: FrameworkSettings,
    registry: resource_registry::ResourceRegistry,
    active: String,
}

#[derive(Debug, PartialEq, Eq)]
enum Event {
    Application(ApplicationEvent),
    Project(ProjectEvent),
}

/// Real egui text shapes in rendered order, with click locations from the
/// actual UI. No separate test implementation of a dialog or its buttons.
struct Screen {
    labels: Vec<(String, egui::Pos2)>,
}

impl Screen {
    fn new(output: &egui::FullOutput) -> Self {
        fn collect(shape: &egui::Shape, labels: &mut Vec<(String, egui::Pos2)>) {
            match shape {
                egui::Shape::Text(text) => labels.push((
                    text.galley.text().to_owned(),
                    text.visual_bounding_rect().center(),
                )),
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        collect(shape, labels);
                    }
                }
                _ => {}
            }
        }
        let mut labels = Vec::new();
        for shape in &output.shapes {
            collect(&shape.shape, &mut labels);
        }
        Self { labels }
    }

    fn text(&self) -> String {
        self.labels
            .iter()
            .map(|(label, _)| label.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn contains(&self, value: &str) -> bool {
        self.text().contains(value)
    }

    fn has(&self, value: &str) {
        assert!(
            self.contains(value),
            "expected {value:?} in:\n{}",
            self.text()
        );
    }

    fn lacks(&self, value: &str) {
        assert!(
            !self.contains(value),
            "unexpected {value:?} in:\n{}",
            self.text()
        );
    }

    fn position(&self, value: &str, index: usize) -> egui::Pos2 {
        self.labels
            .iter()
            .filter(|(label, _)| label == value)
            .nth(index)
            .map(|(_, pos)| *pos)
            .unwrap_or_else(|| panic!("missing button {value:?} #{index} in:\n{}", self.text()))
    }
}

/// An isolated FrameworkHost using the same fields as APP-EXIT-UT's fixture.
/// Actual Controller opens use real saved files, not synthetic pending results.
struct Fixture {
    host: FrameworkHost,
    ctx: egui::Context,
    adapter: Rc<RefCell<AdapterState>>,
    events: Rc<RefCell<Vec<Event>>>,
    a: ProjectContext,
    b: ProjectContext,
    time: f64,
    _scratch: Scratch,
}

impl Fixture {
    fn new(current: bool) -> Self {
        let scratch = Scratch::under(Path::new(
            &std::env::var_os(ROOT).expect("isolated child root"),
        ));
        let a = ProjectContext::new(scratch.0.join("folder-a"));
        let b = ProjectContext::new(scratch.0.join("folder-b 日本語"));
        legacy(&a, "Project-A", "saved-A");
        legacy(&b, "Project-B", "saved-B");
        let adapter = Rc::new(RefCell::new(AdapterState::default()));
        let events = Rc::new(RefCell::new(Vec::new()));
        let app_events = Rc::clone(&events);
        let prj_events = Rc::clone(&events);
        let mut app = Application::new(APP_ID, "Open decision test")
            .project_adapter(Adapter(Rc::clone(&adapter)))
            .on_application_event(move |event| {
                app_events.borrow_mut().push(Event::Application(event))
            })
            .on_project_event(move |event| {
                prj_events.borrow_mut().push(Event::Project(event.clone()))
            });
        let mut controller = ProjectController::new(APP_ID, "Open decision test");
        if current {
            assert_eq!(
                controller.open(
                    a.clone(),
                    app.project_adapter.as_deref_mut().unwrap(),
                    false
                ),
                ProjectCommandResult::Completed
            );
        }
        adapter.borrow_mut().calls.clear();
        adapter.borrow_mut().opened.clear();
        let workspace_registry = workspace::WorkspaceRegistry::new();
        let workspace_docks = workspace_dock::project_workspace(
            workspace_registry
                .get(workspace::DEFAULT_WORKSPACE_ID)
                .unwrap(),
        )
        .unwrap();
        Self {
            host: FrameworkHost {
                config: app.config,
                unsaved_revision_seen: app.unsaved_notification.revision(),
                unsaved_notification: app.unsaved_notification,
                workspace_registry,
                workspace_docks,
                workspace_docks_by_id: Default::default(),
                active_workspace_dock_id: workspace::DEFAULT_WORKSPACE_ID.to_owned(),
                text_editors: app.text_editors,
                text_editor_options: app.text_editor_options,
                log_viewers: app.log_viewers,
                tree_viewers: app.tree_viewers,
                project_panel_provider: app.project_panel_provider,
                project_panel_id: app.project_panel_id,
                project_panel_refresh: app.project_panel_refresh,
                project_panel_selection: Default::default(),
                project_panel_lifecycle: Default::default(),
                project_directory_watcher: None,
                flow_editors: app.flow_editors,
                property_panels: app.property_panels,
                flow_property_links: app.flow_property_links,
                controller_panels: app.controller_panels,
                controller_property_links: app.controller_property_links,
                project_controller: Some(controller),
                project_adapter: app.project_adapter,
                about_renderer: app.about_renderer,
                project_properties_renderer: app.project_properties_renderer,
                commands: app.commands,
                menu_items: app.menu_items,
                status: app.status,
                application_events: app.application_events,
                project_events: app.project_events,
                registry_access_handler: app.registry_access_handler,
                project_ui: Default::default(),
                active_log_dialog: None,
                recent_projects: Default::default(),
                theme_editor: None,
                fonts_initialized: false,
                started_emitted: true,
            },
            ctx: egui::Context::default(),
            adapter,
            events,
            a,
            b,
            time: 0.0,
            _scratch: scratch,
        }
    }

    fn snapshot(&self) -> Snapshot {
        let c = self.host.project_controller.as_ref().unwrap();
        Snapshot {
            session: c.session.clone(),
            metadata: c.project_file.clone(),
            settings: c.framework_settings.clone(),
            registry: c.resource_registry.clone(),
            active: self.adapter.borrow().active.clone(),
        }
    }

    /// Exact file-list and byte comparisons (stronger than a digest comparison)
    /// for both test Projects, including generation files and journals.
    fn files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        fn walk(path: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
            for entry in fs::read_dir(path).unwrap() {
                let entry = entry.unwrap();
                if entry.file_type().unwrap().is_dir() {
                    walk(&entry.path(), files);
                } else {
                    files.insert(entry.path(), fs::read(entry.path()).unwrap());
                }
            }
        }
        let mut files = BTreeMap::new();
        walk(self.a.root(), &mut files);
        walk(self.b.root(), &mut files);
        files
    }

    fn dirty(&mut self, dirty: ProjectDirtyState) {
        self.host
            .project_controller
            .as_mut()
            .unwrap()
            .session
            .as_mut()
            .unwrap()
            .dirty = dirty;
        self.adapter.borrow_mut().active = "dirty-A".into();
    }

    fn synthetic(&mut self, context: ProjectContext, result: ProjectOpenResult) {
        self.host.project_ui.pending_open = Some((context, result, false));
    }

    fn inspect(&mut self, target: ProjectContext) {
        self.host.open_project_at(target.root().to_path_buf());
    }

    /// Render the production dialog and, optionally, exercise the same native
    /// viewport logic and menu request entry as APP-EXIT-UT.
    fn frame(
        &mut self,
        native_exit: bool,
        menu_exit: bool,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        self.time += 0.1;
        let modifiers = events.iter().find_map(|event| match event {
            egui::Event::Key { modifiers, .. } => Some(*modifiers),
            _ => None,
        });
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1400.0, 1000.0),
            )),
            time: Some(self.time),
            modifiers: modifiers.unwrap_or_default(),
            events,
            ..Default::default()
        };
        if native_exit {
            input
                .viewports
                .entry(egui::ViewportId::ROOT)
                .or_default()
                .events
                .push(egui::ViewportEvent::Close);
        }
        let mut frame = eframe::Frame::_new_kittest();
        self.ctx.run_ui(input, |ui| {
            eframe::App::logic(&mut self.host, ui.ctx(), &mut frame);
            self.host.project_shortcuts(ui);
            if menu_exit {
                self.host.request_exit(ui.ctx());
            }
            self.host.project_dialogs(ui.ctx());
        })
    }

    fn render(&mut self) -> Screen {
        // Give egui time to establish the window's initial layout.
        for _ in 0..3 {
            let _ = self.frame(false, false, vec![]);
        }
        Screen::new(&self.frame(false, false, vec![]))
    }

    fn click(&mut self, label: &str, index: usize) {
        let pos = self.render().position(label, index);
        let _ = self.frame(
            false,
            false,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        let _ = self.frame(
            false,
            false,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
    }

    /// Regression cases must exercise the old button on the RED baseline too;
    /// the separate display tests require the new localized label explicitly.
    fn continue_open(&mut self, language: Language) {
        let screen = self.render();
        let old = localization::text("project.attention.open_recovery");
        let label = if screen
            .labels
            .iter()
            .any(|(text, _)| text == language.proceed())
        {
            language.proceed()
        } else {
            &old
        };
        self.click(label, 0);
    }

    fn no_activation(&self) {
        assert!(self.adapter.borrow().opened.is_empty());
        assert!(self.events.borrow().is_empty());
    }
}

/// Validate all eight independent reason flags, order and shared messages.
/// Expected IDs are supplied by each test, not computed from product results.
fn reasons(screen: &Screen, language: Language, expected: &[usize], defaults: bool, denied: bool) {
    let text = screen.text();
    let mut previous = None;
    for &number in expected {
        let reason = language.reasons()[number - 1];
        let offset = text
            .find(reason)
            .unwrap_or_else(|| panic!("R{number:02} missing:\n{text}"));
        assert!(
            previous.is_none_or(|last| last < offset),
            "wrong reason order:\n{text}"
        );
        assert_eq!(
            text.matches(reason).count(),
            1,
            "duplicate reason R{number:02}"
        );
        previous = Some(offset);
    }
    for (index, reason) in language.reasons().iter().enumerate() {
        if !expected.contains(&(index + 1)) {
            screen.lacks(reason);
        }
    }
    assert_eq!(screen.contains(language.defaults()), defaults, "{text}");
    assert_eq!(screen.contains(language.denied()), denied, "{text}");
    screen.has(language.title());
    screen.has(language.proceed());
    screen.has(language.cancel());
    screen.lacks("Open with recovery defaults");
    screen.lacks("復旧用の既定値で開く");
}

fn isolated_reason(
    language: Language,
    candidate: ProjectOpenResult,
    expected: usize,
    defaults: bool,
    denied: bool,
) -> Fixture {
    assert!(project_open::open_requires_user_decision(&candidate));
    assert_eq!(project_open::open_can_continue(&candidate), !denied);
    let mut fixture = Fixture::new(true);
    let before = fixture.snapshot();
    fixture.synthetic(fixture.b.clone(), candidate);
    let screen = fixture.render();
    reasons(&screen, language, &[expected], defaults, denied);
    assert_eq!(fixture.snapshot(), before);
    fixture.no_activation();
    fixture
}

fn count_command(output: &egui::FullOutput, command: egui::ViewportCommand) -> usize {
    output
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .map_or(0, |root| {
            root.commands
                .iter()
                .filter(|value| **value == command)
                .count()
        })
}

const EN: &[Language] = &[Language::En];
const BOTH: &[Language] = &[Language::En, Language::Ja];

// OPEN-UI-UT-01: the target is the candidate, not the current Project.
ui_test!(open_ui_ut_01_candidate, EN, |language| {
    for (current, same_name) in [(true, false), (true, true), (false, false)] {
        let mut f = Fixture::new(current);
        let before = f.snapshot();
        let mut r = result();
        if same_name {
            r.project_file.project.name = "Project-A".into();
        }
        r.framework_settings = F::MissingUseDefaults;
        f.synthetic(f.b.clone(), r.clone());
        let s = f.render();
        s.has(language.target());
        s.has(&r.project_file.project.name);
        s.has(&f.b.root().to_string_lossy());
        s.lacks(&f.a.root().to_string_lossy());
        if !same_name {
            s.lacks("Project-A");
        }
        assert_eq!(f.snapshot(), before);
        f.no_activation();
    }
});

// OPEN-UI-UT-02: committed generation data must not replace the outer Root.
ui_test!(open_ui_ut_02_absolute_root, EN, |language| {
    for generation in [false, true] {
        let mut f = Fixture::new(true);
        let before = f.snapshot();
        let data = if generation {
            let stage = begin_generation(&f.b, "snapshot").unwrap();
            fs::create_dir_all(stage.join("application")).unwrap();
            fs::write(stage.join("application/data"), "generation").unwrap();
            fs::write(
                stage.join("project.toml"),
                metadata("Project-B").to_toml().unwrap(),
            )
            .unwrap();
            fs::write(
                stage.join("framework_settings.toml"),
                settings("Project-B").to_toml().unwrap(),
            )
            .unwrap();
            validate_and_commit_generation(&f.b, "snapshot", APP_ID, PROJECT_ID, |_| Ok(()))
                .unwrap();
            let mut j = journal(StoredOperationKind::Delete);
            j.execution_route = StoredExecutionRoute::Framework;
            j.application = None;
            j.save(&f.b).unwrap();
            Some(generation_path(&f.b, "snapshot").unwrap())
        } else {
            fs::remove_file(f.b.framework_settings_path()).unwrap();
            None
        };
        f.inspect(f.b.clone());
        let pending = f
            .host
            .project_ui
            .pending_open
            .clone()
            .expect("real pending candidate");
        let files = f.files();
        let s = f.render();
        s.has(language.target());
        s.has(&f.b.root().to_string_lossy());
        assert!(f.b.root().is_absolute());
        if let Some(data) = data {
            s.lacks(&data.to_string_lossy());
        }
        assert_eq!(f.host.project_ui.pending_open, Some(pending));
        assert_eq!(f.snapshot(), before);
        assert_eq!(f.files(), files);
        f.no_activation();
    }
});

/// A deleted current directory reliably makes current_dir() fail on Unix.
/// It is not portable to Windows (the OS may lock the current directory).
#[cfg(unix)]
fn unavailable_root(language: Language) {
    let mut f = Fixture::new(true);
    let root = ProjectContext::new("unresolved-relative-root");
    let mut r = result();
    r.framework_settings = F::MissingUseDefaults;
    f.synthetic(root.clone(), r.clone());
    let old = std::env::current_dir().unwrap();
    let deleted = Scratch::under(&f._scratch.0);
    std::env::set_current_dir(&deleted.0).unwrap();
    fs::remove_dir(&deleted.0).unwrap();
    let unavailable = std::env::current_dir().is_err();
    // Restore cwd even if the display assertion or a future implementation panics.
    let capture = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f.render()));
    std::env::set_current_dir(old).unwrap();
    let s = capture.unwrap();
    assert!(unavailable);
    s.has("unresolved-relative-root");
    // Exact path-error translation is not specified; require the selected language.
    let text = s.text().to_lowercase();
    match language {
        Language::En => assert!(
            text.contains("unavailable")
                || text.contains("could not")
                || text.contains("cannot determine")
                || text.contains("unable to")
        ),
        Language::Ja => {
            assert!(text.contains("取得") && (text.contains("できま") || text.contains("不能")))
        }
    }
    assert_eq!(f.host.project_ui.pending_open, Some((root, r, false)));
    f.no_activation();
}

// OPEN-UI-UT-03: resolve only for display; no existence check or reinspection.
ui_test!(open_ui_ut_03_relative_root, BOTH, |language| {
    for root in [
        PathBuf::from("relative 日本語"),
        std::env::current_dir()
            .unwrap()
            .join("nonexistent absolute 日本語"),
    ] {
        let mut f = Fixture::new(true);
        let context = ProjectContext::new(root.clone());
        let mut r = result();
        r.framework_settings = F::MissingUseDefaults;
        f.synthetic(context.clone(), r.clone());
        let before = f.snapshot();
        let s = f.render();
        s.has(
            &std::env::current_dir()
                .unwrap()
                .join(&root)
                .to_string_lossy(),
        );
        s.has(language.proceed());
        assert_eq!(f.host.project_ui.pending_open, Some((context, r, false)));
        assert_eq!(f.snapshot(), before);
        assert!(f.adapter.borrow().calls.is_empty());
        f.no_activation();
    }
    #[cfg(unix)]
    unavailable_root(language);
});

// OPEN-UI-UT-04: missing Framework settings, no technical detail.
ui_test!(open_ui_ut_04_missing, EN, |language| {
    let mut r = result();
    r.framework_settings = F::MissingUseDefaults;
    let mut f = isolated_reason(language, r, 1, true, false);
    f.render().lacks(language.details());
});

// OPEN-UI-UT-05: technical error stays folded until requested.
ui_test!(open_ui_ut_05_invalid_settings, EN, |language| {
    let mut r = result();
    let reason = "framework-parser-reason 日本語";
    r.framework_settings = F::InvalidUseDefaults {
        reason: reason.into(),
    };
    let mut f = isolated_reason(language, r, 2, true, false);
    f.render().lacks(reason);
    f.click(language.details(), 0);
    let s = f.render();
    s.has(reason);
    s.has(language.defaults());
    f.no_activation();
});

// OPEN-UI-UT-06: both Save IDs belong to their own labels.
ui_test!(open_ui_ut_06_save_ids, EN, |language| {
    let mut r = result();
    r.framework_settings = mismatch();
    let mut f = isolated_reason(language, r, 3, true, false);
    let s = f.render();
    s.lacks(PROJECT_ID);
    s.lacks(SETTINGS_ID);
    f.click(language.details(), 0);
    assert_save_ids(&f.render());
    f.no_activation();
});

fn assert_save_ids(s: &Screen) {
    let text = s.text();
    let first = text.find("Project Save ID").expect("Project ID label");
    let second = text.find("Framework Save ID").expect("Framework ID label");
    let p = text.find(PROJECT_ID).expect("Project ID value");
    let f = text.find(SETTINGS_ID).expect("Framework ID value");
    assert!(first < p && p < second && second < f, "{text}");
}

// OPEN-UI-UT-07: conversion is an inspection result, not a save/open result.
ui_test!(open_ui_ut_07_converted, EN, |language| {
    let mut r = result();
    r.application_compatibility = converted(Some("converted-detail".into()), false);
    let mut f = isolated_reason(language, r, 4, false, false);
    let s = f.render();
    s.has("converted-detail");
    s.lacks(language.details());
    s.lacks("Project opened");
    s.lacks("Project saved");
});

// OPEN-UI-UT-08: incompatibility remains a refusal regardless of reason.
ui_test!(open_ui_ut_08_incompatible, EN, |language| {
    let mut r = result();
    r.application_compatibility = incompatible(Some("incompatible-detail".into()), false);
    let mut f = isolated_reason(language, r, 5, false, true);
    f.render().has("incompatible-detail");
});

// OPEN-UI-UT-09: only the existing can_open flag controls consistency refusal.
ui_test!(open_ui_ut_09_inconsistent, EN, |language| {
    for can_open in [false, true] {
        let mut r = result();
        r.application_consistency =
            inconsistent(Some("inconsistent-detail".into()), can_open, false, false);
        let mut f = isolated_reason(language, r, 6, false, !can_open);
        f.render().has("inconsistent-detail");
    }
});

const KINDS: [StoredOperationKind; 6] = [
    StoredOperationKind::Import,
    StoredOperationKind::Export,
    StoredOperationKind::Rename,
    StoredOperationKind::Move,
    StoredOperationKind::Delete,
    StoredOperationKind::Replace,
];

// OPEN-UI-UT-10: every operation kind and ID; never expose private payload.
ui_test!(open_ui_ut_10_pending_journal, BOTH, |language| {
    for kind in KINDS {
        let mut r = result();
        r.pending_resource_operation = J::Pending(journal(kind));
        let mut f = isolated_reason(language, r, 7, false, false);
        let s = f.render();
        s.lacks(OPERATION_ID);
        s.lacks(PAYLOAD_SECRET);
        f.click(language.details(), 0);
        let s = f.render();
        s.has(language.choose("Operation ID", "操作ID"));
        s.has(language.choose("Operation type", "操作種別"));
        s.has(OPERATION_ID);
        s.has(language.kind(kind));
        s.lacks(PAYLOAD_SECRET);
        f.no_activation();
    }
});

// OPEN-UI-UT-11: invalid journal is distinct from a pending operation.
ui_test!(open_ui_ut_11_invalid_journal, EN, |language| {
    let mut r = result();
    r.pending_resource_operation = J::Invalid {
        reason: "journal-parser-error".into(),
    };
    let mut f = isolated_reason(language, r, 8, false, false);
    f.render().lacks("journal-parser-error");
    f.click(language.details(), 0);
    let s = f.render();
    s.has("journal-parser-error");
    s.lacks("Operation ID");
    s.lacks("Operation type");
});

// OPEN-UI-UT-12: independent reason, handled, can_open and can_recover axes.
ui_test!(open_ui_ut_12_application_flags, EN, |language| {
    for reason in [
        None,
        Some(String::new()),
        Some("raw application reason 日本語".to_owned()),
    ] {
        for handled in [false, true] {
            for number in [4, 5] {
                let mut r = result();
                r.application_compatibility = if number == 4 {
                    converted(reason.clone(), handled)
                } else {
                    incompatible(reason.clone(), handled)
                };
                let mut f = isolated_reason(language, r, number, false, number == 5);
                let s = f.render();
                assert_eq!(
                    s.contains("raw application reason 日本語"),
                    reason.as_ref().is_some_and(|v| !v.is_empty())
                );
                s.lacks(language.details());
            }
            for can_open in [false, true] {
                for can_recover in [false, true] {
                    let mut r = result();
                    r.application_consistency =
                        inconsistent(reason.clone(), can_open, can_recover, handled);
                    let mut f = isolated_reason(language, r, 6, false, !can_open);
                    let s = f.render();
                    assert_eq!(
                        s.contains("raw application reason 日本語"),
                        reason.as_ref().is_some_and(|v| !v.is_empty())
                    );
                    s.lacks(language.details());
                }
            }
        }
    }
});

// OPEN-UI-UT-13: independent 4 x 3 x 3 x 3 decision matrix.
ui_test!(open_ui_ut_13_matrix, EN, |language| {
    let mut counts = [0, 0, 0];
    let mut failures = Vec::new();
    for f_index in 0..4 {
        for c in 0..3 {
            for s in 0..3 {
                for j in 0..3 {
                    let id = format!("OPEN-UI-UT-13-F{f_index}-C{c}-S{s}-J{j}");
                    let expected: Vec<_> = [
                        [0, 1, 2, 3][f_index],
                        [0, 4, 5][c],
                        [0, 6, 6][s],
                        [0, 7, 8][j],
                    ]
                    .into_iter()
                    .filter(|v| *v != 0)
                    .collect();
                    let denied = c == 2 || s == 2;
                    counts[if expected.is_empty() {
                        0
                    } else if denied {
                        2
                    } else {
                        1
                    }] += 1;
                    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let mut r = result();
                        r.framework_settings = match f_index {
                            0 => F::Loaded(settings("Project-B")),
                            1 => F::MissingUseDefaults,
                            2 => F::InvalidUseDefaults {
                                reason: "matrix-framework".into(),
                            },
                            _ => mismatch(),
                        };
                        r.application_compatibility = match c {
                            0 => C::Compatible,
                            1 => converted(None, false),
                            _ => incompatible(None, false),
                        };
                        r.application_consistency = match s {
                            0 => S::Consistent,
                            _ => inconsistent(None, s == 1, false, false),
                        };
                        r.pending_resource_operation = match j {
                            0 => J::None,
                            1 => J::Pending(journal(StoredOperationKind::Delete)),
                            _ => J::Invalid {
                                reason: "matrix-journal".into(),
                            },
                        };
                        assert_eq!(
                            project_open::open_requires_user_decision(&r),
                            !expected.is_empty()
                        );
                        assert_eq!(project_open::open_can_continue(&r), !denied);
                        let mut f = Fixture::new(true);
                        if expected.is_empty() {
                            f.render().lacks(language.title());
                        } else {
                            f.synthetic(f.b.clone(), r);
                            reasons(&f.render(), language, &expected, f_index != 0, denied);
                            f.no_activation();
                        }
                    }));
                    if outcome.is_err() {
                        failures.push(id);
                    }
                }
            }
        }
    }
    assert_eq!(counts, [1, 47, 60]);
    assert!(failures.is_empty(), "failed cases: {failures:?}");
});

// OPEN-UI-UT-14: separate fold state, empty detail and no-detail variants.
ui_test!(open_ui_ut_14_independent_details, EN, |language| {
    for ids in [true, false] {
        let mut f = Fixture::new(true);
        let mut r = result();
        let (first, second) = if ids {
            r.framework_settings = mismatch();
            r.pending_resource_operation = J::Pending(journal(StoredOperationKind::Delete));
            (PROJECT_ID, OPERATION_ID)
        } else {
            r.framework_settings = F::InvalidUseDefaults {
                reason: "framework-detail".into(),
            };
            r.pending_resource_operation = J::Invalid {
                reason: "journal-detail".into(),
            };
            ("framework-detail", "journal-detail")
        };
        r.application_compatibility = incompatible(None, false);
        f.synthetic(f.b.clone(), r);
        let s = f.render();
        s.lacks(first);
        s.lacks(second);
        f.click(language.details(), 0);
        let s = f.render();
        s.has(first);
        s.lacks(second);
        // Close the first item before locating the second (the English detail
        // field caption may also be "Details").
        f.click(language.details(), 0);
        f.render().lacks(first);
        f.click(language.details(), 1);
        let s = f.render();
        s.lacks(first);
        s.has(second);
        s.has(language.denied());
        s.has(language.defaults());
        f.click(language.details(), 0);
        let s = f.render();
        s.has(first);
        s.has(second);
        s.lacks(PAYLOAD_SECRET);
        f.no_activation();
    }
    for (invalid_framework, invalid_journal) in [(true, false), (false, true), (true, true)] {
        let mut f = Fixture::new(true);
        let mut r = result();
        if invalid_framework {
            r.framework_settings = F::InvalidUseDefaults {
                reason: String::new(),
            };
        }
        if invalid_journal {
            r.pending_resource_operation = J::Invalid {
                reason: String::new(),
            };
        }
        f.synthetic(f.b.clone(), r);
        f.render().lacks(language.details());
    }
});

/// Write a real mismatch before inspection (not a fabricated authorization).
fn mismatch_on_disk(context: &ProjectContext, id: &str) {
    let mut value = settings("candidate");
    value.save_id = Some(id.to_owned());
    fs::write(context.framework_settings_path(), value.to_toml().unwrap()).unwrap();
}

// OPEN-UI-UT-15: frame retention and reset after same/different candidate.
ui_test!(open_ui_ut_15_detail_reset, EN, |language| {
    let mut f = Fixture::new(true);
    mismatch_on_disk(&f.b, SETTINGS_ID);
    mismatch_on_disk(&f.a, "other-framework-id");
    let before = f.snapshot();
    let files = f.files();
    let other = f.a.clone();
    let target = f.b.clone();
    for (candidate, id) in [
        (target.clone(), SETTINGS_ID),
        (target, SETTINGS_ID),
        (other, "other-framework-id"),
    ] {
        f.inspect(candidate);
        let pending = f.host.project_ui.pending_open.clone();
        f.render().lacks(id);
        let calls = f.adapter.borrow().calls.clone();
        f.click(language.details(), 0);
        for _ in 0..3 {
            f.render().has(id);
        }
        assert_eq!(f.host.project_ui.pending_open, pending);
        assert_eq!(f.adapter.borrow().calls, calls);
        f.click(language.cancel(), 0);
        assert!(f.host.project_ui.pending_open.is_none());
        assert_eq!(f.snapshot(), before);
        assert_eq!(f.files(), files);
        f.no_activation();
    }
    let mut fresh = Fixture::new(true);
    mismatch_on_disk(&fresh.b, SETTINGS_ID);
    fresh.inspect(fresh.b.clone());
    fresh.render().lacks(SETTINGS_ID);
});

// OPEN-UI-UT-16: both locales, labels, reason text and original data.
ui_test!(open_ui_ut_16_localization, BOTH, |language| {
    for n in 1..=8 {
        let mut r = result();
        r.project_file.project.name = "候補 Project-X".into();
        match n {
            1 => r.framework_settings = F::MissingUseDefaults,
            2 => {
                r.framework_settings = F::InvalidUseDefaults {
                    reason: "raw-framework-日本語".into(),
                }
            }
            3 => r.framework_settings = mismatch(),
            4 => {
                r.application_compatibility =
                    converted(Some("raw-application-日本語".into()), false)
            }
            5 => {
                r.application_compatibility =
                    incompatible(Some("raw-application-日本語".into()), false)
            }
            6 => {
                r.application_consistency =
                    inconsistent(Some("raw-application-日本語".into()), true, false, false)
            }
            7 => r.pending_resource_operation = J::Pending(journal(StoredOperationKind::Move)),
            _ => {
                r.pending_resource_operation = J::Invalid {
                    reason: "raw-journal-日本語".into(),
                }
            }
        }
        let mut f = isolated_reason(language, r, n, n <= 3, n == 5);
        let s = f.render();
        s.has(language.target());
        s.has("候補 Project-X");
        s.has(&f.b.root().to_string_lossy());
        if (4..=6).contains(&n) {
            s.has("raw-application-日本語");
        }
        if [2, 3, 7, 8].contains(&n) {
            f.click(language.details(), 0);
            let s = f.render();
            match n {
                2 | 8 => {
                    s.has(language.choose("Details", "詳細理由"));
                    s.has(if n == 2 {
                        "raw-framework-日本語"
                    } else {
                        "raw-journal-日本語"
                    });
                }
                3 => assert_save_ids(&s),
                7 => {
                    s.has(language.choose("Operation ID", "操作ID"));
                    s.has(language.choose("Operation type", "操作種別"));
                    s.has(language.kind(StoredOperationKind::Move));
                }
                _ => unreachable!(),
            }
        }
        if n == 3 && language == Language::Ja {
            f.render()
                .has("ProjectとFramework設定の保存識別情報が異なります。");
        }
    }
    let mut r = result();
    r.application_consistency = inconsistent(None, false, false, false);
    isolated_reason(language, r, 6, false, true);
    // All six localized operation kinds are also checked by UT-10.
    #[cfg(unix)]
    unavailable_root(language);
});

/// Successful normal Open or accepted decision must activate exactly once.
fn assert_opened(f: &Fixture, target: &ProjectContext, name: &str, payload: &str) {
    assert_eq!(
        f.adapter.borrow().opened,
        [(target.clone(), target.clone(), Some("test-v1".into()))],
    );
    assert_eq!(f.adapter.borrow().active, payload);
    assert_eq!(
        f.host
            .project_controller
            .as_ref()
            .unwrap()
            .session
            .as_ref()
            .unwrap()
            .context(),
        Some(target),
    );
    assert_eq!(
        *f.events.borrow(),
        [Event::Project(ProjectEvent::new(
            ProjectEventKind::Opened,
            Some(target.root().to_path_buf()),
            Some(name.into()),
        ))],
    );
}

// OPEN-UI-UT-17: errors and normal opens never show the decision window.
ui_test!(open_ui_ut_17_normal_and_error, EN, |language| {
    {
        let mut f = Fixture::new(true);
        f.render().lacks(language.title());
        assert!(f.host.project_ui.pending_open.is_none());
        f.no_activation();
        let files = f.files();
        f.inspect(f.b.clone());
        f.render().lacks(language.title());
        assert_opened(&f, &f.b, "Project-B", "saved-B");
        assert!(f.host.project_ui.pending_open.is_none());
        assert_eq!(f.files(), files);
    }
    {
        let mut f = Fixture::new(true);
        f.adapter.borrow_mut().fail_inspect = true;
        let before = f.snapshot();
        let files = f.files();
        f.inspect(f.b.clone());
        assert!(f.host.project_ui.message.is_some());
        f.render().lacks(language.title());
        assert!(f.host.project_ui.pending_open.is_none());
        assert_eq!(f.snapshot(), before);
        assert_eq!(f.files(), files);
        f.no_activation();
    }
});

// OPEN-UI-UT-18: use the real disabled button, never direct accept for UI test.
ui_test!(open_ui_ut_18_blocked_button, EN, |language| {
    for (incompat, inconsistency) in [(true, false), (false, true), (true, true)] {
        let mut f = Fixture::new(true);
        if incompat {
            f.adapter.borrow_mut().compatibility = incompatible(Some("blocked-C".into()), false);
        }
        if inconsistency {
            f.adapter.borrow_mut().consistency =
                inconsistent(Some("blocked-S".into()), false, true, false);
        }
        let before = f.snapshot();
        let files = f.files();
        f.inspect(f.b.clone());
        let pending = f
            .host
            .project_ui
            .pending_open
            .clone()
            .expect("blocked candidate");
        assert!(!project_open::open_can_continue(&pending.1));
        let calls = f.adapter.borrow().calls.clone();
        f.continue_open(language);
        assert_eq!(f.host.project_ui.pending_open, Some(pending));
        assert_eq!(f.adapter.borrow().calls, calls);
        assert_eq!(f.snapshot(), before);
        assert_eq!(f.files(), files);
        f.no_activation();
        f.click(language.cancel(), 0);
        assert!(f.host.project_ui.pending_open.is_none());
        assert_eq!(f.snapshot(), before);
        f.no_activation();
    }
});

// OPEN-UI-UT-19: real acceptance, activation failure, stale metadata rejection.
ui_test!(open_ui_ut_19_continue, EN, |language| {
    for expand in [false, true] {
        for outcome in 0..3 {
            let mut f = Fixture::new(true);
            mismatch_on_disk(&f.b, SETTINGS_ID);
            f.adapter.borrow_mut().fail_open = outcome == 1;
            let before = f.snapshot();
            f.inspect(f.b.clone());
            let pending = f
                .host
                .project_ui
                .pending_open
                .clone()
                .expect("real inspected candidate");
            assert_eq!(pending.0, f.b);
            assert!(!pending.2);
            assert_eq!(f.snapshot(), before);
            f.no_activation();
            let before_detail = f.files();
            if expand {
                f.click(language.details(), 0);
                assert_save_ids(&f.render());
            }
            assert_eq!(f.host.project_ui.pending_open, Some(pending));
            assert_eq!(f.snapshot(), before);
            assert_eq!(f.files(), before_detail);
            if outcome == 2 {
                fs::write(
                    f.b.project_file_path(),
                    metadata("changed-after-inspection").to_toml().unwrap(),
                )
                .unwrap();
            }
            let files = f.files();
            f.continue_open(language);
            assert!(f.host.project_ui.pending_open.is_none());
            assert_eq!(f.files(), files);
            if outcome == 0 {
                assert_opened(&f, &f.b, "Project-B", "saved-B");
                let controller = f.host.project_controller.as_ref().unwrap();
                assert_eq!(controller.framework_settings, FrameworkSettings::default());
                assert!(controller.session.as_ref().unwrap().dirty.framework);
            } else {
                assert_eq!(
                    f.adapter.borrow().opened.len(),
                    if outcome == 1 { 1 } else { 0 }
                );
                assert_eq!(f.snapshot(), before);
                assert!(f.events.borrow().is_empty());
                assert!(f.host.project_ui.message.is_some());
            }
            let attempts = f.adapter.borrow().opened.len();
            let events = f.events.borrow().len();
            f.render().lacks(language.title());
            assert_eq!(f.adapter.borrow().opened.len(), attempts);
            assert_eq!(f.events.borrow().len(), events);
        }
    }
});

// OPEN-UI-UT-20: cancel discards one-shot controller authorization, too.
ui_test!(open_ui_ut_20_cancel, EN, |language| {
    for same_root in [false, true] {
        for blocked in [false, true] {
            let mut f = Fixture::new(true);
            let target = if same_root { f.a.clone() } else { f.b.clone() };
            mismatch_on_disk(&target, SETTINGS_ID);
            f.dirty(ProjectDirtyState {
                metadata: true,
                framework: true,
                application: true,
            });
            if blocked {
                f.adapter.borrow_mut().compatibility = incompatible(None, false);
            }
            let before = f.snapshot();
            let files = f.files();
            f.host
                .open_project_at_confirmed(target.root().to_path_buf(), true);
            let (context, r, confirmed) = f
                .host
                .project_ui
                .pending_open
                .clone()
                .expect("inspected candidate");
            assert!(confirmed);
            f.click(language.details(), 0);
            assert_save_ids(&f.render());
            f.click(language.cancel(), 0);
            assert!(f.host.project_ui.pending_open.is_none());
            let rejected = f.host.project_controller.as_mut().unwrap().accept_open(
                context,
                r,
                f.host.project_adapter.as_deref_mut().unwrap(),
                confirmed,
            );
            assert!(
                matches!(rejected, ProjectCommandResult::Failed(ref msg) if msg.contains("requires controller inspection"))
            );
            assert_eq!(f.snapshot(), before);
            assert_eq!(f.files(), files);
            f.no_activation();
            let previous_calls = f.adapter.borrow().calls.len();
            f.host
                .open_project_at_confirmed(target.root().to_path_buf(), true);
            assert!(f.host.project_ui.pending_open.is_some());
            assert!(f.adapter.borrow().calls.len() > previous_calls);
            f.render().lacks(SETTINGS_ID);
            f.no_activation();
        }
    }
});

/// Issue each of the three established Application exit requests.
fn exit_request(f: &mut Fixture, route: usize) -> egui::FullOutput {
    match route {
        0 => f.frame(true, false, vec![]),
        1 => f.frame(false, true, vec![]),
        _ => {
            let output = f.frame(
                false,
                false,
                vec![egui::Event::Key {
                    key: egui::Key::F4,
                    physical_key: Some(egui::Key::F4),
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::ALT,
                }],
            );
            let _ = f.frame(
                false,
                false,
                vec![egui::Event::Key {
                    key: egui::Key::F4,
                    physical_key: Some(egui::Key::F4),
                    pressed: false,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
            output
        }
    }
}

// OPEN-UI-UT-21: pending Open excludes duplicate exits; cancellation releases it.
ui_test!(open_ui_ut_21_exit_wait, EN, |language| {
    for route in 0..3 {
        for blocked in [false, true] {
            for expanded in [false, true] {
                let mut f = Fixture::new(true);
                f.dirty(ProjectDirtyState {
                    application: true,
                    ..Default::default()
                });
                mismatch_on_disk(&f.b, SETTINGS_ID);
                if blocked {
                    f.adapter.borrow_mut().compatibility = incompatible(None, false);
                }
                let before = f.snapshot();
                let files = f.files();
                f.host
                    .open_project_at_confirmed(f.b.root().to_path_buf(), true);
                let pending = f
                    .host
                    .project_ui
                    .pending_open
                    .clone()
                    .expect("real candidate");
                if expanded {
                    f.click(language.details(), 0);
                }
                let calls = f.adapter.borrow().calls.clone();
                for _ in 0..2 {
                    let output = exit_request(&mut f, route);
                    assert_eq!(count_command(&output, egui::ViewportCommand::Close), 0);
                    if route == 0 {
                        assert_eq!(
                            count_command(&output, egui::ViewportCommand::CancelClose),
                            1
                        );
                    }
                    assert!(f.host.project_ui.pending_dirty.is_none());
                    assert!(!f.host.project_ui.exit_authorized);
                    assert_eq!(f.host.project_ui.pending_open, Some(pending.clone()));
                    let s = f.render();
                    s.has(language.reasons()[2]);
                    assert_eq!(s.contains(SETTINGS_ID), expanded);
                    assert_eq!(s.contains(language.denied()), blocked);
                    assert_eq!(f.snapshot(), before);
                    assert_eq!(f.files(), files);
                    assert_eq!(f.adapter.borrow().calls, calls);
                    f.no_activation();
                }
                f.click(language.cancel(), 0);
                assert!(f.host.project_ui.pending_open.is_none());
                let output = exit_request(&mut f, route);
                assert_eq!(count_command(&output, egui::ViewportCommand::Close), 0);
                assert!(matches!(
                    f.host.project_ui.pending_dirty,
                    Some(PendingDirtyAction::Exit)
                ));
                assert_eq!(
                    f.events
                        .borrow()
                        .iter()
                        .filter(
                            |event| **event == Event::Application(ApplicationEvent::CloseRequested)
                        )
                        .count(),
                    1
                );
                assert_eq!(f.snapshot(), before);
                assert_eq!(f.files(), files);
            }
        }
    }
});

// OPEN-UI-UT-22: dirty-owner and decision outcome cross-product.
ui_test!(open_ui_ut_22_dirty_order, EN, |language| {
    for owner in 0..5 {
        for outcome in 0..4 {
            let mut f = Fixture::new(true);
            let dirty = ProjectDirtyState {
                metadata: owner == 0 || owner == 3,
                framework: owner == 1 || owner == 3,
                application: owner == 2 || owner == 3,
            };
            f.dirty(dirty);
            if owner == 4 {
                f.host.unsaved_notification.mark_unsaved();
            }
            f.adapter.borrow_mut().compatibility =
                converted(Some("dirty-open-conversion".into()), false);
            f.adapter.borrow_mut().fail_open = outcome == 3;
            let mut before = f.snapshot();
            if owner == 4 {
                before.session.as_mut().unwrap().dirty.application = true;
            }
            let files = f.files();
            f.inspect(f.b.clone());
            assert!(
                matches!(&f.host.project_ui.pending_dirty, Some(PendingDirtyAction::Open(root)) if root == f.b.root())
            );
            assert!(f.host.project_ui.pending_open.is_none());
            assert!(f.adapter.borrow().calls.is_empty());
            assert_eq!(f.snapshot(), before);
            f.no_activation();
            let dirty_title = localization::text("project.unsaved.title");
            let s = f.render();
            s.has(&dirty_title);
            s.lacks(language.title());
            if outcome == 0 {
                f.click(language.cancel(), 0);
            } else {
                f.click(&localization::text("project.unsaved.close"), 0);
                assert!(f.host.project_ui.pending_dirty.is_none());
                let pending = f
                    .host
                    .project_ui
                    .pending_open
                    .as_ref()
                    .expect("decision after dirty approval");
                assert!(pending.2);
                assert_eq!(pending.0, f.b);
                assert_eq!(f.snapshot(), before);
                f.no_activation();
                let s = f.render();
                s.has(language.title());
                s.has("Project-B");
                s.has(&f.b.root().to_string_lossy());
                if outcome == 1 {
                    f.click(language.cancel(), 0);
                } else {
                    f.continue_open(language);
                }
            }
            assert!(f.host.project_ui.pending_dirty.is_none());
            assert!(f.host.project_ui.pending_open.is_none());
            assert_eq!(f.files(), files);
            if outcome == 2 {
                assert_opened(&f, &f.b, "Project-B", "saved-B");
            } else {
                assert_eq!(f.snapshot(), before);
                assert!(f.events.borrow().is_empty());
                assert_eq!(
                    f.adapter.borrow().opened.len(),
                    if outcome == 3 { 1 } else { 0 }
                );
                if outcome == 3 {
                    assert!(f.host.project_ui.message.is_some());
                }
            }
        }
    }
});

/// COV-only frame: render the real dialog without invoking unrelated Host lifecycle
/// paths while dependencies are temporarily absent. Size is in logical points.
fn cov_frame(f: &mut Fixture, size: egui::Vec2, events: Vec<egui::Event>) -> egui::FullOutput {
    f.time += 0.1;
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
        time: Some(f.time),
        events,
        ..Default::default()
    };
    f.ctx.run_ui(input, |ui| f.host.project_dialogs(ui.ctx()))
}

/// Let the real window and scroll state settle before sampling its output.
fn cov_render(f: &mut Fixture, size: egui::Vec2) -> egui::FullOutput {
    for _ in 0..3 {
        let _ = cov_frame(f, size, vec![]);
    }
    cov_frame(f, size, vec![])
}

/// Preserve each text shape's actual clip rectangle, including nested shapes.
fn cov_texts(output: &egui::FullOutput) -> Vec<(&egui::epaint::TextShape, egui::Rect)> {
    fn collect<'a>(
        shape: &'a egui::Shape,
        clip: egui::Rect,
        texts: &mut Vec<(&'a egui::epaint::TextShape, egui::Rect)>,
    ) {
        match shape {
            egui::Shape::Text(text) => texts.push((text, clip)),
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    collect(shape, clip, texts);
                }
            }
            _ => {}
        }
    }

    let mut texts = Vec::new();
    for shape in &output.shapes {
        collect(&shape.shape, shape.clip_rect, &mut texts);
    }
    texts
}

/// Return the visible text bounds and effective clip region for an exact label.
/// One logical point allows for the renderer's pixel rounding at a clip boundary.
fn cov_visible(
    output: &egui::FullOutput,
    size: egui::Vec2,
    label: &str,
) -> Option<(egui::Rect, egui::Rect)> {
    let viewport = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
    cov_texts(output).into_iter().find_map(|(text, clip)| {
        let rect = text.visual_bounding_rect();
        let clip = clip.intersect(viewport);
        (text.galley.text() == label
            && !text.galley.elided
            && clip.expand(1.0).contains(rect.min)
            && clip.expand(1.0).contains(rect.max))
        .then_some((rect, clip))
    })
}

/// Click the actual text position only if it is within the rendered clip region.
fn cov_click(f: &mut Fixture, size: egui::Vec2, label: &str) {
    let output = cov_render(f, size);
    let pos = cov_visible(&output, size, label)
        .unwrap_or_else(|| panic!("button {label:?} not visible in {size:?}"))
        .0
        .center();
    let _ = cov_frame(
        f,
        size,
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let _ = cov_frame(
        f,
        size,
        vec![egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
}

/// Compare every detail flag without adding production trait implementations.
fn cov_details(f: &Fixture) -> [bool; 5] {
    let d = &f.host.project_ui.open_decision_details;
    [
        d.invalid_settings,
        d.save_id_mismatch,
        d.pending_operation,
        d.invalid_journal,
        d.reset_scroll,
    ]
}

/// Prepare a real, dirty-current-Project decision with expanded technical details.
fn cov_pending(language: Language) -> Fixture {
    let mut f = Fixture::new(true);
    f.dirty(ProjectDirtyState {
        application: true,
        ..Default::default()
    });
    mismatch_on_disk(&f.b, SETTINGS_ID);
    f.host
        .open_project_at_confirmed(f.b.root().to_path_buf(), true);
    let pending = f.host.project_ui.pending_open.as_ref().unwrap();
    assert_eq!(pending.0, f.b);
    assert!(pending.2);
    assert!(project_open::open_can_continue(&pending.1));
    f.click(language.details(), 0);
    assert_eq!(cov_details(&f), [false, true, false, false, false]);
    f
}

// OPEN-UI-COV-001: inject the base lookup without modifying process cwd.
#[test]
fn open_ui_cov_01_absolute_root_boundary() {
    use std::cell::Cell;

    let base = std::env::current_dir().unwrap().join("not-inspected-base");
    let absolute = base.join("absolute-missing-root");
    let relative = Path::new("missing-component").join("..").join("root");
    let calls = Cell::new(0);
    let resolved = open_decision_absolute_root(&absolute, || {
        calls.set(calls.get() + 1);
        Err(std::io::ErrorKind::NotFound.into())
    });
    assert_eq!(resolved, Some(absolute), "COV-001-A");
    assert_eq!(calls.get(), 0, "COV-001-A");

    calls.set(0);
    assert_eq!(
        open_decision_absolute_root(&relative, || {
            calls.set(calls.get() + 1);
            Ok(base.clone())
        }),
        Some(base.join("missing-component").join("..").join("root")),
        "COV-001-B"
    );
    assert_eq!(calls.get(), 1, "COV-001-B");

    calls.set(0);
    assert_eq!(
        open_decision_absolute_root(&relative, || {
            calls.set(calls.get() + 1);
            Err(std::io::ErrorKind::PermissionDenied.into())
        }),
        None,
        "COV-001-C"
    );
    assert_eq!(calls.get(), 1, "COV-001-C");

    calls.set(0);
    assert_eq!(
        open_decision_absolute_root(&relative, || {
            calls.set(calls.get() + 1);
            Ok(PathBuf::from("relative-base"))
        }),
        None,
        "COV-001-D"
    );
    assert_eq!(calls.get(), 1, "COV-001-D");

    #[cfg(windows)]
    {
        calls.set(0);
        let root = Path::new(r"D:relative-root");
        let base = PathBuf::from(r"C:\absolute-base");
        assert!(!root.is_absolute(), "COV-001-E fixture");
        assert!(base.is_absolute(), "COV-001-E fixture");
        assert!(!base.join(root).is_absolute(), "COV-001-E fixture");
        assert_eq!(
            open_decision_absolute_root(root, || {
                calls.set(calls.get() + 1);
                Ok(base)
            }),
            None,
            "COV-001-E"
        );
        assert_eq!(calls.get(), 1, "COV-001-E");
    }
}

// OPEN-UI-COV-002: exercise the real private drawing boundary in both locales.
ui_test!(open_ui_cov_02_target_lookup, BOTH, |language| {
    use std::cell::Cell;

    let f = Fixture::new(true);
    let before = f.snapshot();
    let files = f.files();
    let mut r = result();
    r.project_file.project.name = "Stored candidate name 日本語".into();
    let original_result = r.clone();
    let relative = PathBuf::from("relative candidate 日本語");
    let base = f.b.root().to_path_buf();
    let unavailable = language.choose(
        "The absolute Project Root could not be determined.",
        "Project Rootの絶対パスを取得できません。",
    );
    for case in ["A", "B", "C", "D"] {
        let root = if case == "C" {
            base.clone()
        } else {
            relative.clone()
        };
        let context = ProjectContext::new(root.clone());
        let original_context = context.clone();
        let ctx = egui::Context::default();
        let calls = Cell::new(0);
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1400.0, 1000.0),
                )),
                ..Default::default()
            },
            |ui| {
                let calls_before = calls.get();
                open_decision_target(ui, &context, &r, || {
                    calls.set(calls.get() + 1);
                    match case {
                        "A" => Err(std::io::ErrorKind::NotFound.into()),
                        "B" => Ok(PathBuf::from("invalid-relative-base")),
                        _ => Ok(base.clone()),
                    }
                });
                assert_eq!(
                    calls.get() - calls_before,
                    if case == "C" { 0 } else { 1 },
                    "COV-002-{case}: lookup per draw"
                );
            },
        );
        let screen = Screen::new(&output);
        let labels: Vec<_> = screen
            .labels
            .iter()
            .map(|(label, _)| label.as_str())
            .collect();
        let failed = case == "A" || case == "B";
        let expected = if failed || case == "C" {
            root
        } else {
            base.join(&relative)
        };
        assert!(labels.contains(&language.target()), "COV-002-{case}");
        assert!(
            labels.contains(&r.project_file.project.name.as_str()),
            "COV-002-{case}"
        );
        assert!(
            labels.contains(&expected.to_string_lossy().as_ref()),
            "COV-002-{case}: {labels:?}"
        );
        assert_eq!(
            labels.contains(&unavailable),
            failed,
            "COV-002-{case}: {labels:?}"
        );
        if failed {
            assert!(
                !labels.contains(&base.join(&relative).to_string_lossy().as_ref()),
                "COV-002-{case}: fabricated absolute Root"
            );
        }
        screen.lacks("project.attention.");
        assert_eq!(calls.get() == 0, case == "C", "COV-002-{case}");
        assert_eq!(context, original_context, "COV-002-{case}");
        assert_eq!(r, original_result, "COV-002-{case}");
        assert_eq!(f.snapshot(), before, "COV-002-{case}");
        assert_eq!(f.files(), files, "COV-002-{case}");
        assert!(f.adapter.borrow().calls.is_empty(), "COV-002-{case}");
        f.no_activation();
    }
});

// OPEN-UI-COV-003: absent Open context is not a public Open operation.
ui_test!(open_ui_cov_03_missing_context, EN, |language| {
    for (case, existing) in [("A", false), ("B", true)] {
        let mut f = if existing {
            cov_pending(language)
        } else {
            let mut f = Fixture::new(true);
            f.dirty(ProjectDirtyState {
                application: true,
                ..Default::default()
            });
            f
        };
        let before = f.snapshot();
        let files = f.files();
        let pending = f.host.project_ui.pending_open.clone();
        let details = cov_details(&f);
        let calls = f.adapter.borrow().calls.clone();
        let mut incoming = result();
        incoming.project_file.project.name = "Unexpected context-less candidate".into();
        incoming.framework_settings = F::MissingUseDefaults;
        f.host
            .handle_project_result(ProjectCommandResult::NeedsOpenDecision(incoming), None);
        assert_eq!(f.host.project_ui.pending_open, pending, "COV-003-{case}");
        assert_eq!(cov_details(&f), details, "COV-003-{case}");
        assert_eq!(f.snapshot(), before, "COV-003-{case}");
        assert_eq!(f.files(), files, "COV-003-{case}");
        assert_eq!(f.adapter.borrow().calls, calls, "COV-003-{case}");
        f.no_activation();
    }
});

// OPEN-UI-COV-004: independently remove Controller or Adapter only in the fixture.
ui_test!(open_ui_cov_04_continue_missing_dependency, EN, |language| {
    let size = egui::vec2(1400.0, 1000.0);
    for (case, missing_controller) in [("A", true), ("B", false)] {
        let mut f = cov_pending(language);
        let before = f.snapshot();
        let files = f.files();
        let pending = f.host.project_ui.pending_open.clone();
        let details = cov_details(&f);
        let calls = f.adapter.borrow().calls.clone();
        assert_eq!(
            f.host.unsaved_revision_seen,
            f.host.unsaved_notification.revision(),
            "COV-004-{case}: fixture must be synchronized"
        );
        if missing_controller {
            let controller = f.host.project_controller.take().unwrap();
            cov_click(&mut f, size, language.proceed());
            assert_eq!(f.host.project_ui.pending_open, pending, "COV-004-A");
            assert_eq!(cov_details(&f), details, "COV-004-A");
            f.host.project_controller = Some(controller);
        } else {
            let adapter = f.host.project_adapter.take().unwrap();
            cov_click(&mut f, size, language.proceed());
            assert!(f.host.project_ui.pending_open.is_none(), "COV-004-B");
            assert_eq!(cov_details(&f), [false; 5], "COV-004-B");
            f.host.project_adapter = Some(adapter);
        }
        assert_eq!(f.snapshot(), before, "COV-004-{case}");
        assert_eq!(f.files(), files, "COV-004-{case}");
        assert_eq!(f.adapter.borrow().calls, calls, "COV-004-{case}");
        f.no_activation();
    }
});

// OPEN-UI-COV-005: Cancel clears UI state even with no Controller to discard.
ui_test!(open_ui_cov_05_cancel_missing_controller, EN, |language| {
    let mut f = cov_pending(language);
    let before = f.snapshot();
    let files = f.files();
    let calls = f.adapter.borrow().calls.clone();
    let controller = f.host.project_controller.take().unwrap();
    cov_click(&mut f, egui::vec2(1400.0, 1000.0), language.cancel());
    assert!(f.host.project_ui.pending_open.is_none(), "COV-005");
    assert_eq!(cov_details(&f), [false; 5], "COV-005");
    f.host.project_controller = Some(controller);
    assert_eq!(f.snapshot(), before, "COV-005");
    assert_eq!(f.files(), files, "COV-005");
    assert_eq!(f.adapter.borrow().calls, calls, "COV-005");
    f.no_activation();
});

/// Send genuine scroll input to the clipped body. Do not set egui scroll state.
fn cov_scroll(f: &mut Fixture, size: egui::Vec2, body: egui::Rect, delta: f32) {
    let _ = cov_frame(
        f,
        size,
        vec![
            egui::Event::PointerMoved(body.center()),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, delta),
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
}

/// Record each wrapped row only when its actual glyph mesh bounds fit into the
/// effective clip. Key by the complete original string and retain all row indices
/// across scrolling frames; merely finding an offscreen galley is insufficient.
fn cov_observe_rows(
    output: &egui::FullOutput,
    size: egui::Vec2,
    observed: &mut BTreeMap<String, Vec<bool>>,
) {
    let viewport = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
    for (text, clip) in cov_texts(output) {
        let Some(rows) = observed.get_mut(text.galley.text()) else {
            continue;
        };
        assert!(!text.galley.elided, "COV-006: truncated text");
        assert_eq!(text.angle, 0.0, "COV-006: unexpected rotated text");
        let clip = clip.intersect(viewport).expand(1.0);
        if rows.is_empty() {
            rows.resize(text.galley.rows.len(), false);
        }
        assert_eq!(rows.len(), text.galley.rows.len(), "COV-006: changed wrap");
        for (index, row) in text.galley.rows.iter().enumerate() {
            let rect = if row.visuals.mesh.is_empty() {
                row.rect().translate(text.pos.to_vec2())
            } else {
                row.visuals
                    .mesh_bounds
                    .translate(row.pos.to_vec2() + text.pos.to_vec2())
            };
            if clip.contains(rect.min) && clip.contains(rect.max) {
                rows[index] = true;
            }
        }
    }
}

/// Require that a dialog's fixed action labels can be reached at every scroll
/// position, independently of the body's currently visible reason rows.
fn cov_actions_visible(
    output: &egui::FullOutput,
    size: egui::Vec2,
    language: Language,
    blocked: bool,
) {
    let mut missing = Vec::new();
    for (label, required) in [
        (language.proceed(), true),
        (language.cancel(), true),
        (language.denied(), blocked),
    ] {
        if required && cov_visible(output, size, label).is_none() {
            let matching: Vec<_> = cov_texts(output)
                .into_iter()
                .filter(|(text, _)| text.galley.text() == label)
                .map(|(text, clip)| (text.visual_bounding_rect(), clip, text.galley.elided))
                .collect();
            missing.push(format!(
                "{label:?}: matching (glyph bounds, clip, elided) = {matching:?}"
            ));
        }
    }
    assert!(
        missing.is_empty(),
        "COV-006 {size:?} blocked={blocked}: actions not fully visible: {missing:?}"
    );
}

/// Observe each no-input frame without accepting a later layout in place of the
/// original fourth-frame assertion. When that sample lacks actions, continue the
/// diagnostic alone to see whether the window grows to a usable layout and if
/// egui requests the intervening repaints.
fn cov_trace_initial_layout(
    f: &mut Fixture,
    size: egui::Vec2,
    language: Language,
    blocked: bool,
) -> egui::FullOutput {
    let mut fourth = None;
    let mut missing_initial_actions = Vec::new();
    for frame in 1..=24 {
        let output = cov_frame(f, size, vec![]);
        let target = cov_visible(&output, size, language.target());
        let proceed = cov_visible(&output, size, language.proceed()).is_some();
        let cancel = cov_visible(&output, size, language.cancel()).is_some();
        let refusal = cov_visible(&output, size, language.denied()).is_some();
        let ready = target.is_some() && proceed && cancel && (!blocked || refusal);
        let window = f
            .ctx
            .memory(|m| m.area_rect(egui::Id::new("project_open_decision")));
        let repaint = output
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .map(|root| root.repaint_delay);
        eprintln!(
            "COV-006-LAYOUT {} size={size:?} blocked={blocked} frame={frame} \
             content={:?} window={window:?} body={:?} proceed={proceed} cancel={cancel} \
             refusal={refusal} repaint={repaint:?}",
            language.locale(),
            f.ctx.content_rect(),
            target.map(|(_, clip)| clip)
        );
        if frame <= 4 && target.is_some() && !ready {
            missing_initial_actions.push(frame);
        }
        if frame == 4 {
            fourth = Some(output);
            if ready {
                assert!(
                    missing_initial_actions.is_empty(),
                    "COV-006: visible body preceded actions in frames {missing_initial_actions:?}"
                );
                break;
            }
        } else if frame > 4 && ready {
            break;
        }
    }
    fourth.expect("COV-006: original fourth frame")
}

/// Run one real viewport and decision condition; the numbered test aggregates
/// failures so an early clipping issue cannot hide the other viewport cases.
fn cov_scroll_case(language: Language, size: egui::Vec2, blocked: bool) {
    let mut f = Fixture::new(true);
    let name = "Long candidate name 日本語 "
        .repeat(16)
        .trim_end()
        .to_owned();
    let root = f._scratch.0.join("long-project-root-".repeat(4));
    fs::rename(f.b.root(), &root).unwrap();
    f.b = ProjectContext::new(root);
    fs::write(f.b.project_file_path(), metadata(&name).to_toml().unwrap()).unwrap();
    let detail = "framework-save-id-".repeat(26);
    mismatch_on_disk(&f.b, &detail);
    mismatch_on_disk(&f.a, "different-candidate-save-id");
    let compatibility = "Compatibility reason 日本語 segment. ".repeat(72);
    let consistency = "Consistency reason 日本語 segment. ".repeat(56);
    f.adapter.borrow_mut().compatibility = if blocked {
        incompatible(Some(compatibility.clone()), false)
    } else {
        converted(Some(compatibility.clone()), false)
    };
    f.adapter.borrow_mut().consistency =
        inconsistent(Some(consistency.clone()), true, false, false);

    let before = f.snapshot();
    let files = f.files();
    f.inspect(f.b.clone());
    let pending = f.host.project_ui.pending_open.clone().unwrap();
    assert_eq!(pending.0, f.b, "COV-006: real inspected candidate");
    assert_eq!(project_open::open_can_continue(&pending.1), !blocked);
    let calls = f.adapter.borrow().calls.clone();

    let first = cov_trace_initial_layout(&mut f, size, language, blocked);
    let (target_at_start, body) = cov_visible(&first, size, language.target())
        .expect("COV-006: initial target should be visible");
    eprintln!("COV-006 initial target bounds={target_at_start:?}, body clip={body:?}");
    cov_actions_visible(&first, size, language, blocked);
    assert!(
        !body.contains(
            cov_visible(&first, size, language.cancel())
                .unwrap()
                .0
                .center()
        ),
        "COV-006: Cancel must be outside scroll body"
    );
    assert!(!cov_details(&f)[1], "COV-006: initial collapse");

    let mut observed = BTreeMap::new();
    for value in [
        language.target().to_owned(),
        name.clone(),
        f.b.root().to_string_lossy().into_owned(),
        language
            .choose(
                "Framework settings Save ID does not match the Project Save ID.",
                "Framework設定のSave IDが一致しません。ProjectとFramework設定の保存識別情報が異なります。",
            )
            .into(),
        language.defaults().into(),
        language.details().into(),
        "Project Save ID".into(),
        PROJECT_ID.into(),
        "Framework Save ID".into(),
        detail.clone(),
        language.reasons()[if blocked { 4 } else { 3 }].into(),
        compatibility.clone(),
        language.reasons()[5].into(),
        consistency.clone(),
    ] {
        observed.insert(value, Vec::new());
    }

    let mut moved = false;
    let mut expanded = false;
    for _ in 0..100 {
        let output = cov_render(&mut f, size);
        cov_actions_visible(&output, size, language, blocked);
        cov_observe_rows(&output, size, &mut observed);
        moved |= cov_visible(&output, size, language.target()).is_none_or(|(rect, clip)| {
            rect.top() - clip.top() < target_at_start.top() - body.top() - 4.0
        });
        if !expanded && cov_visible(&output, size, language.details()).is_some() {
            cov_click(&mut f, size, language.details());
            assert!(cov_details(&f)[1], "COV-006: details click");
            expanded = true;
            continue;
        }
        if expanded
            && moved
            && observed
                .values()
                .all(|rows| !rows.is_empty() && rows.iter().all(|v| *v))
        {
            break;
        }
        // Step is smaller than either viewport's clipped scroll area,
        // so successive samples overlap and cannot jump over a text row.
        cov_scroll(&mut f, size, body, -96.0);
    }
    assert!(moved && expanded, "COV-006: no real scroll/detail input");
    for (label, rows) in &observed {
        assert!(
            !rows.is_empty() && rows.iter().all(|visible| *visible),
            "COV-006 {size:?} blocked={blocked}: incomplete rows {rows:?} for {label:?}"
        );
    }
    if blocked {
        cov_click(&mut f, size, language.proceed());
        assert_eq!(f.host.project_ui.pending_open, Some(pending.clone()));
        assert!(cov_details(&f)[1]);
    }
    assert_eq!(f.host.project_ui.pending_open, Some(pending));
    assert_eq!(f.snapshot(), before);
    assert_eq!(f.files(), files);
    assert_eq!(f.adapter.borrow().calls, calls);
    f.no_activation();

    cov_click(&mut f, size, language.cancel());
    assert!(f.host.project_ui.pending_open.is_none());
    assert_eq!(cov_details(&f), [false; 5]);
    assert_eq!(f.snapshot(), before);
    assert_eq!(f.files(), files);
    assert_eq!(f.adapter.borrow().calls, calls);
    f.no_activation();

    // Exercise both same-target and different-target reinspection.
    let target = if blocked { f.a.clone() } else { f.b.clone() };
    f.inspect(target.clone());
    let again = f.host.project_ui.pending_open.clone().unwrap();
    assert_eq!(again.0, target);
    let output = cov_render(&mut f, size);
    let (target_after, new_body) = cov_visible(&output, size, language.target())
        .expect("COV-006: new decision did not return to scroll start");
    assert!(
        ((target_after.top() - new_body.top()) - (target_at_start.top() - body.top())).abs() <= 2.0,
        "COV-006: new decision scroll start differs"
    );
    assert_eq!(cov_details(&f), [false; 5]);
    let screen = Screen::new(&output);
    screen.lacks(&detail);
    cov_actions_visible(&output, size, language, blocked);
    assert_eq!(f.snapshot(), before);
    assert_eq!(f.files(), files);
    f.no_activation();

    if blocked {
        cov_click(&mut f, size, language.cancel());
        assert_eq!(f.snapshot(), before);
        f.no_activation();
    } else {
        cov_click(&mut f, size, language.proceed());
        assert_opened(&f, &target, &name, "saved-B");
    }
    assert!(f.host.project_ui.pending_open.is_none());
    assert_eq!(f.files(), files);
}

// OPEN-UI-COV-006: actual scrolled glyph visibility, buttons, and decision reset.
ui_test!(open_ui_cov_06_scroll_and_reset, BOTH, |language| {
    let mut failures = Vec::new();
    for size in [egui::vec2(1400.0, 1000.0), egui::vec2(640.0, 480.0)] {
        for blocked in [false, true] {
            eprintln!("COV-006 {} {size:?} blocked={blocked}", language.locale());
            if std::panic::catch_unwind(|| cov_scroll_case(language, size, blocked)).is_err() {
                failures.push(format!("{size:?} blocked={blocked}"));
            }
        }
    }
    assert!(failures.is_empty(), "COV-006 failed: {failures:?}");
});

/// Find a real, visible body fragment even if a resize has scrolled the
/// target heading out of view. The returned clip is suitable for wheel input.
fn cov_body_clip(
    output: &egui::FullOutput,
    size: egui::Vec2,
    labels: &[String],
) -> Option<egui::Rect> {
    let viewport = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
    cov_texts(output).into_iter().find_map(|(text, clip)| {
        let clip = clip.intersect(viewport);
        (labels
            .iter()
            .any(|label| label.as_str() == text.galley.text())
            && clip.intersects(text.visual_bounding_rect()))
        .then_some(clip)
    })
}

/// At initialization or a viewport change, reject a visible body without
/// fixed actions on any sampled frame. Only an invisible sizing pass is allowed.
fn cov_resize_sample(
    f: &mut Fixture,
    size: egui::Vec2,
    language: Language,
    blocked: bool,
    labels: &[String],
) -> egui::FullOutput {
    let mut fourth = None;
    for frame in 1..=4 {
        let output = cov_frame(f, size, vec![]);
        let body = cov_body_clip(&output, size, labels);
        eprintln!(
            "COV-007-LAYOUT {} size={size:?} blocked={blocked} frame={frame} body={body:?}",
            language.locale()
        );
        if body.is_some() {
            cov_actions_visible(&output, size, language, blocked);
        }
        if frame == 4 {
            assert!(body.is_some(), "COV-007: no body in fourth frame");
            cov_actions_visible(&output, size, language, blocked);
            fourth = Some(output);
        }
    }
    fourth.expect("COV-007: fourth frame")
}

/// At a new size, return to the beginning by real wheel input, then observe
/// every wrapped glyph row with fresh row indices for that viewport.
fn cov_resize_rows(
    f: &mut Fixture,
    size: egui::Vec2,
    language: Language,
    blocked: bool,
    labels: &[String],
) {
    let mut output = cov_resize_sample(f, size, language, blocked, labels);
    let body = cov_body_clip(&output, size, labels).expect("COV-007: missing scroll body");
    assert!(
        !body.contains(
            cov_visible(&output, size, language.cancel())
                .unwrap()
                .0
                .center()
        ),
        "COV-007-A: Cancel inside long scroll body"
    );
    for _ in 0..100 {
        if cov_visible(&output, size, language.target()).is_some() {
            break;
        }
        let body = cov_body_clip(&output, size, labels).expect("COV-007: missing scroll body");
        cov_scroll(f, size, body, 96.0);
        output = cov_render(f, size);
        cov_actions_visible(&output, size, language, blocked);
    }
    assert!(
        cov_visible(&output, size, language.target()).is_some(),
        "COV-007: cannot scroll back to target"
    );
    let mut observed: BTreeMap<String, Vec<bool>> = labels
        .iter()
        .cloned()
        .map(|label| (label, Vec::new()))
        .collect();
    let mut moved = false;
    for _ in 0..100 {
        cov_actions_visible(&output, size, language, blocked);
        cov_observe_rows(&output, size, &mut observed);
        moved |= cov_visible(&output, size, language.target()).is_none();
        if moved
            && observed
                .values()
                .all(|rows| !rows.is_empty() && rows.iter().all(|visible| *visible))
        {
            break;
        }
        let body = cov_body_clip(&output, size, labels).expect("COV-007: missing scroll body");
        cov_scroll(f, size, body, -96.0);
        output = cov_render(f, size);
    }
    assert!(moved, "COV-007: no real long-body scrolling");
    for (label, rows) in &observed {
        assert!(
            !rows.is_empty() && rows.iter().all(|visible| *visible),
            "COV-007 {size:?}: incomplete rows {rows:?} for {label:?}"
        );
    }
}

/// A: resize one pending long Project without replacing its expanded decision.
fn cov_resize_case(language: Language, blocked: bool) {
    let small = egui::vec2(640.0, 480.0);
    let large = egui::vec2(1400.0, 1000.0);
    let mut f = Fixture::new(true);
    let name = "Resize candidate 日本語 ".repeat(16).trim_end().to_owned();
    let root = f._scratch.0.join("resize-project-root-".repeat(4));
    fs::rename(f.b.root(), &root).unwrap();
    f.b = ProjectContext::new(root);
    fs::write(f.b.project_file_path(), metadata(&name).to_toml().unwrap()).unwrap();
    let detail = "resize-framework-save-id-".repeat(26);
    mismatch_on_disk(&f.b, &detail);
    let compatibility = "Compatibility reason 日本語 segment. ".repeat(72);
    let consistency = "Consistency reason 日本語 segment. ".repeat(56);
    f.adapter.borrow_mut().compatibility = if blocked {
        incompatible(Some(compatibility.clone()), false)
    } else {
        converted(Some(compatibility.clone()), false)
    };
    f.adapter.borrow_mut().consistency =
        inconsistent(Some(consistency.clone()), true, false, false);
    let labels = [
        language.target().to_owned(),
        name.clone(),
        f.b.root().to_string_lossy().into_owned(),
        language
            .choose(
                "Framework settings Save ID does not match the Project Save ID.",
                "Framework設定のSave IDが一致しません。ProjectとFramework設定の保存識別情報が異なります。",
            )
            .into(),
        language.defaults().into(),
        language.details().into(),
        "Project Save ID".into(),
        PROJECT_ID.into(),
        "Framework Save ID".into(),
        detail,
        language.reasons()[if blocked { 4 } else { 3 }].into(),
        compatibility,
        language.reasons()[5].into(),
        consistency,
    ];
    let before = f.snapshot();
    let files = f.files();
    f.inspect(f.b.clone());
    let pending = f.host.project_ui.pending_open.clone().unwrap();
    assert_eq!(pending.0, f.b);
    assert_eq!(project_open::open_can_continue(&pending.1), !blocked);
    let calls = f.adapter.borrow().calls.clone();

    // Expand once using the actual disclosure button, while still at 640x480.
    let mut output = cov_resize_sample(&mut f, small, language, blocked, &labels);
    assert_eq!(cov_details(&f), [false; 5]);
    for _ in 0..100 {
        if cov_visible(&output, small, language.details()).is_some() {
            break;
        }
        let body = cov_body_clip(&output, small, &labels).expect("COV-007: missing scroll body");
        cov_scroll(&mut f, small, body, -96.0);
        output = cov_render(&mut f, small);
        cov_actions_visible(&output, small, language, blocked);
    }
    cov_click(&mut f, small, language.details());
    let details = [false, true, false, false, false];
    assert_eq!(cov_details(&f), details);

    // Preserve failures from each size, including the return to the small
    // viewport; a failure at the large size cannot mask that later observation.
    let mut failures = Vec::new();
    for (stage, size) in [("initial", small), ("grow", large), ("shrink", small)] {
        eprintln!(
            "COV-007-A {} {stage} {size:?} blocked={blocked}",
            language.locale()
        );
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            cov_resize_rows(&mut f, size, language, blocked, &labels);
            if blocked {
                cov_click(&mut f, size, language.proceed());
            }
            assert_eq!(f.host.project_ui.pending_open, Some(pending.clone()));
            assert_eq!(cov_details(&f), details);
            assert_eq!(f.snapshot(), before);
            assert_eq!(f.files(), files);
            assert_eq!(f.adapter.borrow().calls, calls);
            f.no_activation();
        }))
        .is_err()
        {
            failures.push(stage);
        } else {
            eprintln!("COV-007-A stage {stage} PASS");
        }
    }
    assert!(failures.is_empty(), "COV-007-A failed stages: {failures:?}");
    if blocked {
        cov_click(&mut f, small, language.cancel());
        assert_eq!(f.snapshot(), before);
        assert_eq!(f.adapter.borrow().calls, calls);
        f.no_activation();
    } else {
        cov_click(&mut f, small, language.proceed());
        assert_opened(&f, &f.b, &name, "saved-B");
        let mut expected_calls = calls;
        expected_calls.push("activate");
        assert_eq!(f.adapter.borrow().calls, expected_calls);
    }
    assert!(f.host.project_ui.pending_open.is_none());
    assert_eq!(cov_details(&f), [false; 5]);
    assert_eq!(f.files(), files);
}

/// B: a short real decision should fit without scroll input or excessive
/// unused space between its final body glyph and the first fixed action.
fn cov_compact_case(language: Language, size: egui::Vec2, blocked: bool) {
    let mut f = Fixture::new(true);
    fs::remove_file(f.b.framework_settings_path()).unwrap();
    if blocked {
        f.adapter.borrow_mut().compatibility = incompatible(None, false);
    }
    let mut labels = vec![
        language.target().to_owned(),
        "Project-B".into(),
        f.b.root().to_string_lossy().into_owned(),
        language.reasons()[0].into(),
        language.defaults().into(),
    ];
    if blocked {
        labels.push(language.reasons()[4].into());
    }
    let before = f.snapshot();
    let files = f.files();
    f.inspect(f.b.clone());
    let pending = f.host.project_ui.pending_open.clone().unwrap();
    assert_eq!(pending.0, f.b);
    assert_eq!(project_open::open_can_continue(&pending.1), !blocked);
    let calls = f.adapter.borrow().calls.clone();

    let output = cov_resize_sample(&mut f, size, language, blocked, &labels);
    let (target, body) = cov_visible(&output, size, language.target()).unwrap();
    let last = labels.last().unwrap();
    for label in &labels {
        assert!(
            cov_visible(&output, size, label).is_some(),
            "COV-007-B: short body not fully visible: {label:?}"
        );
    }
    let last_bottom = cov_visible(&output, size, last).unwrap().0.bottom();
    let footer_top = cov_visible(
        &output,
        size,
        if blocked {
            language.denied()
        } else {
            language.proceed()
        },
    )
    .unwrap()
    .0
    .top();
    let gap = footer_top - last_bottom;
    // Allow separator, normal style spacing and two interaction rows. This
    // is a generous regression bound in logical points, not a fixed UI size.
    let style = f.ctx.global_style();
    let spacing = &style.spacing;
    let max_gap = 2.0 * spacing.interact_size.y + 4.0 * spacing.item_spacing.y;
    assert!(
        (-1.0..=max_gap).contains(&gap),
        "COV-007-B: body/footer gap={gap} max={max_gap}"
    );

    for delta in [-96.0, 96.0] {
        cov_scroll(&mut f, size, body, delta);
        let output = cov_render(&mut f, size);
        cov_actions_visible(&output, size, language, blocked);
        let (after, clip) = cov_visible(&output, size, language.target()).unwrap();
        assert!(
            ((after.top() - clip.top()) - (target.top() - body.top())).abs() <= 1.0,
            "COV-007-B: short body scrolls unnecessarily"
        );
        for label in &labels {
            assert!(cov_visible(&output, size, label).is_some());
        }
    }
    if blocked {
        cov_click(&mut f, size, language.proceed());
    }
    assert_eq!(f.host.project_ui.pending_open, Some(pending));
    assert_eq!(cov_details(&f), [false; 5]);
    assert_eq!(f.snapshot(), before);
    assert_eq!(f.files(), files);
    assert_eq!(f.adapter.borrow().calls, calls);
    f.no_activation();

    if blocked {
        cov_click(&mut f, size, language.cancel());
        assert_eq!(f.snapshot(), before);
        assert_eq!(f.adapter.borrow().calls, calls);
        f.no_activation();
    } else {
        cov_click(&mut f, size, language.proceed());
        assert_opened(&f, &f.b, "Project-B", "saved-B");
        let mut expected_calls = calls;
        expected_calls.push("activate");
        assert_eq!(f.adapter.borrow().calls, expected_calls);
    }
    assert!(f.host.project_ui.pending_open.is_none());
    assert_eq!(cov_details(&f), [false; 5]);
    assert_eq!(f.files(), files);
}

// OPEN-UI-COV-007: independent resize and compact-body locale/decision cases.
ui_test!(open_ui_cov_07_resize_and_compact, BOTH, |language| {
    let mut failures = Vec::new();
    for blocked in [false, true] {
        eprintln!("COV-007-A {} blocked={blocked}", language.locale());
        if std::panic::catch_unwind(|| cov_resize_case(language, blocked)).is_err() {
            failures.push(format!("A blocked={blocked}"));
        } else {
            eprintln!("COV-007-A {} blocked={blocked} PASS", language.locale());
        }
        for size in [egui::vec2(640.0, 480.0), egui::vec2(1400.0, 1000.0)] {
            eprintln!("COV-007-B {} {size:?} blocked={blocked}", language.locale());
            if std::panic::catch_unwind(|| cov_compact_case(language, size, blocked)).is_err() {
                failures.push(format!("B {size:?} blocked={blocked}"));
            } else {
                eprintln!(
                    "COV-007-B {} {size:?} blocked={blocked} PASS",
                    language.locale()
                );
            }
        }
    }
    assert!(failures.is_empty(), "COV-007 failed: {failures:?}");
});
