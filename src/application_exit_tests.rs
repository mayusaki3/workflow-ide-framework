//! APP-EXIT-UT: regression tests for the actual FrameworkHost exit path.
//! Native input is synthesized through egui; OS window lifetime is tested separately.

use super::*;
use crate::{
    application_event::ApplicationEvent,
    project::ProjectContext,
    project_adapter::ApplicationProjectAdapter,
    project_controller::{ProjectCommandResult, ProjectController},
    project_event::ProjectEventKind,
    project_open::{FrameworkSettingsOpen, PendingResourceOperationOpen, ProjectOpenResult},
    project_resource::{
        NewProjectStoragePolicy, ProjectDataCompatibility, ProjectDataConsistency,
        ProjectDirtyState, ResourceReference, ResourceScope,
    },
    project_save::ApplicationSaveResult,
};
use std::{cell::RefCell, rc::Rc};

/// A Close/Exit must never inspect, activate or save Application data.
struct ExitAdapter;

impl ApplicationProjectAdapter for ExitAdapter {
    type Error = &'static str;

    fn initialize_project(&mut self, _: &ProjectContext) -> Result<(), Self::Error> {
        Ok(())
    }

    fn inspect_project_data(
        &mut self,
        _: &ProjectContext,
        _: Option<&str>,
    ) -> Result<ProjectDataCompatibility, Self::Error> {
        panic!("Exit must not inspect an Open candidate");
    }

    fn check_project_consistency(
        &mut self,
        _: &ProjectContext,
    ) -> Result<ProjectDataConsistency, Self::Error> {
        panic!("Exit must not check an Open candidate");
    }

    fn open_project_data(
        &mut self,
        _: &ProjectContext,
        _: &ProjectContext,
        _: Option<&str>,
    ) -> Result<(), Self::Error> {
        panic!("Exit must not activate an Open candidate");
    }

    fn save_project_data(
        &mut self,
        _: &ProjectContext,
        _: &str,
    ) -> Result<ApplicationSaveResult, Self::Error> {
        panic!("Exit must not save implicitly");
    }

    fn save_project_data_as(
        &mut self,
        _: Option<&ProjectContext>,
        _: &ProjectContext,
        _: &str,
    ) -> Result<ApplicationSaveResult, Self::Error> {
        panic!("Exit must not save as implicitly");
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ObservedEvent {
    Application(ApplicationEvent),
    Project(ProjectEventKind),
}

use ObservedEvent::{Application as AppEvent, Project as PrjEvent};

/// Project state that must not change before a successful Close.
#[derive(Debug, PartialEq)]
struct Snapshot {
    session: Option<project_lifecycle::ProjectSession>,
    metadata: Option<project::ProjectFile>,
    settings: framework_settings::FrameworkSettings,
    registry: resource_registry::ResourceRegistry,
}

/// A headless host using the real controller, lifecycle dispatchers and egui
/// frame hook. No filesystem or OS windows are created by this fixture.
struct Fixture {
    host: FrameworkHost,
    ctx: egui::Context,
    events: Rc<RefCell<Vec<ObservedEvent>>>,
    time: f64,
}

impl Fixture {
    /// Create either no Project, a stored in-memory Project or an unsaved Project.
    /// The stored path is only an identity; the adapter never writes to it.
    fn new(project: bool, stored: bool, dirty: ProjectDirtyState) -> Self {
        let events = Rc::new(RefCell::new(Vec::new()));
        let app_events = Rc::clone(&events);
        let prj_events = Rc::clone(&events);
        let mut app = Application::new("org.test.exit", "Exit")
            .project_adapter(ExitAdapter)
            .on_application_event(move |event| {
                app_events.borrow_mut().push(AppEvent(event));
            })
            .on_project_event(move |event| {
                prj_events.borrow_mut().push(PrjEvent(event.kind));
            });
        let mut controller = ProjectController::new("org.test.exit", "Exit");
        if project {
            let root = stored.then(|| ProjectContext::new("app-exit-test-project"));
            assert_eq!(
                controller.new_project(
                    "Exit Project",
                    "en-US",
                    Some("test metadata".into()),
                    if stored {
                        NewProjectStoragePolicy::Required
                    } else {
                        NewProjectStoragePolicy::Deferred
                    },
                    root,
                    app.project_adapter.as_deref_mut().unwrap(),
                ),
                ProjectCommandResult::Completed
            );
            controller
                .register_resource(
                    ResourceReference::new(ResourceScope::Project, "registered.txt").unwrap(),
                )
                .unwrap();
            controller.session.as_mut().unwrap().dirty = dirty;
        }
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
            events,
            time: 0.0,
        }
    }

    /// Feed a real egui viewport input to eframe::App::logic. Optionally also
    /// invoke the existing menu exit entry or render the real confirmation.
    fn frame(
        &mut self,
        close_viewport: Option<egui::ViewportId>,
        menu_exit: bool,
        dialog: bool,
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
                egui::vec2(800.0, 600.0),
            )),
            time: Some(self.time),
            events,
            modifiers: modifiers.unwrap_or_default(),
            ..Default::default()
        };
        if let Some(viewport) = close_viewport {
            input
                .viewports
                .entry(viewport)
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
            if dialog {
                self.host.project_dialogs(ui.ctx());
            }
        })
    }

    /// Root viewport Close event with no real window.
    fn native_exit(&mut self) -> egui::FullOutput {
        self.frame(Some(egui::ViewportId::ROOT), false, false, vec![])
    }

    /// Drive the same request_exit entry used by the File menu.
    fn menu_exit(&mut self) -> egui::FullOutput {
        self.frame(None, true, false, vec![])
    }

    /// Click the actual existing confirmation button, not a separate test gate.
    fn answer(&mut self, approve: bool) -> egui::FullOutput {
        let key = if approve {
            "project.unsaved.close"
        } else {
            "common.cancel"
        };
        let label = localization::text(key);
        for _ in 0..3 {
            let _ = self.frame(None, false, true, vec![]);
        }
        let output = self.frame(None, false, true, vec![]);
        let pos = output
            .shapes
            .iter()
            .find_map(|shape| text_position(&shape.shape, &label))
            .expect("confirmation button must be rendered");
        let _ = self.frame(
            None,
            false,
            true,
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
        self.frame(
            None,
            false,
            true,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        )
    }

    /// Preserve complete controller state across a rejected or pending exit.
    fn snapshot(&self) -> Snapshot {
        let controller = self.host.project_controller.as_ref().unwrap();
        Snapshot {
            session: controller.session.clone(),
            metadata: controller.project_file.clone(),
            settings: controller.framework_settings.clone(),
            registry: controller.resource_registry.clone(),
        }
    }

    fn pending_exit(&self) -> bool {
        matches!(
            self.host.project_ui.pending_dirty,
            Some(PendingDirtyAction::Exit)
        )
    }

    /// Project CloseRequested retains its existing confirmation-stage contract.
    /// All other lifecycle events are checked, including exact order/count.
    fn events(&self) -> Vec<ObservedEvent> {
        self.events
            .borrow()
            .iter()
            .copied()
            .filter(|event| *event != PrjEvent(ProjectEventKind::CloseRequested))
            .collect()
    }
}

/// Locate the confirmation's actual text shape within egui's output.
fn text_position(shape: &egui::Shape, label: &str) -> Option<egui::Pos2> {
    match shape {
        egui::Shape::Text(text) if text.galley.text() == label => {
            Some(text.visual_bounding_rect().center())
        }
        egui::Shape::Vec(shapes) => shapes.iter().find_map(|shape| text_position(shape, label)),
        _ => None,
    }
}

/// Count a specific command sent to the root viewport in one frame.
fn command_count(output: &egui::FullOutput, command: egui::ViewportCommand) -> usize {
    output
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .map_or(0, |viewport| {
            viewport
                .commands
                .iter()
                .filter(|value| **value == command)
                .count()
        })
}

fn assert_waiting(output: &egui::FullOutput) {
    assert_eq!(command_count(output, egui::ViewportCommand::Close), 0);
}

fn dirty_application() -> ProjectDirtyState {
    ProjectDirtyState {
        application: true,
        ..Default::default()
    }
}

#[test]
fn app_exit_ut_01_native_root_only() {
    let mut fixture = Fixture::new(true, true, dirty_application());
    let before = fixture.snapshot();
    let output = fixture.frame(None, false, false, vec![]);
    assert_eq!(
        command_count(&output, egui::ViewportCommand::CancelClose),
        0
    );
    assert_waiting(&output);
    let output = fixture.frame(
        Some(egui::ViewportId::from_hash_of("floating-panel")),
        false,
        false,
        vec![],
    );
    assert_eq!(
        command_count(&output, egui::ViewportCommand::CancelClose),
        0
    );
    assert_waiting(&output);
    assert!(fixture.events().is_empty());
    assert_eq!(fixture.snapshot(), before);

    let output = fixture.native_exit();
    assert_eq!(
        command_count(&output, egui::ViewportCommand::CancelClose),
        1
    );
    assert_waiting(&output);
    assert!(fixture.pending_exit());
    assert_eq!(
        fixture.events(),
        [AppEvent(ApplicationEvent::CloseRequested)]
    );
    assert_eq!(fixture.snapshot(), before);
}

#[test]
fn app_exit_ut_02_clean_or_no_project() {
    for has_project in [false, true] {
        for native in [false, true] {
            let mut fixture = Fixture::new(has_project, true, Default::default());
            let output = if native {
                fixture.native_exit()
            } else {
                fixture.menu_exit()
            };
            if native {
                assert_eq!(
                    command_count(&output, egui::ViewportCommand::CancelClose),
                    1
                );
            }
            assert_eq!(command_count(&output, egui::ViewportCommand::Close), 1);
            assert!(!fixture.pending_exit());
            assert!(fixture.snapshot().session.is_none());
            let mut expected = vec![AppEvent(ApplicationEvent::CloseRequested)];
            if has_project {
                expected.push(PrjEvent(ProjectEventKind::Closed));
            }
            expected.push(AppEvent(ApplicationEvent::Closing));
            assert_eq!(fixture.events(), expected);
        }
    }
}

#[test]
fn app_exit_ut_03_dirty_owners_and_unsynced_edit() {
    let metadata = ProjectDirtyState {
        metadata: true,
        ..Default::default()
    };
    let framework = ProjectDirtyState {
        framework: true,
        ..Default::default()
    };
    for (stored, dirty, unsynced) in [
        (true, metadata, false),
        (true, framework, false),
        (true, dirty_application(), false),
        (false, dirty_application(), false),
        (true, Default::default(), true),
    ] {
        for native in [false, true] {
            let mut fixture = Fixture::new(true, stored, dirty);
            let mut before = fixture.snapshot();
            if unsynced {
                fixture.host.unsaved_notification.mark_unsaved();
                before.session.as_mut().unwrap().dirty.application = true;
            }
            let output = if native {
                fixture.native_exit()
            } else {
                fixture.menu_exit()
            };
            if native {
                assert_eq!(
                    command_count(&output, egui::ViewportCommand::CancelClose),
                    1
                );
            }
            assert_waiting(&output);
            assert!(fixture.pending_exit());
            assert_eq!(fixture.snapshot(), before);
            assert_eq!(
                fixture.events(),
                [AppEvent(ApplicationEvent::CloseRequested)]
            );
        }
    }
}

#[test]
fn app_exit_ut_04_cancel_and_retry() {
    let mut fixture = Fixture::new(true, true, dirty_application());
    let before = fixture.snapshot();
    let _ = fixture.menu_exit();
    assert!(fixture.pending_exit());
    let output = fixture.answer(false);
    assert_waiting(&output);
    assert!(fixture.host.project_ui.pending_dirty.is_none());
    assert_eq!(fixture.snapshot(), before);
    assert_eq!(
        fixture.events(),
        [AppEvent(ApplicationEvent::CloseRequested)]
    );

    let output = fixture.native_exit();
    assert_eq!(
        command_count(&output, egui::ViewportCommand::CancelClose),
        1
    );
    assert_waiting(&output);
    assert!(fixture.pending_exit());
    assert_eq!(
        fixture.events(),
        [
            AppEvent(ApplicationEvent::CloseRequested),
            AppEvent(ApplicationEvent::CloseRequested),
        ]
    );
}

#[test]
fn app_exit_ut_05_approval_commits_once() {
    let mut fixture = Fixture::new(true, true, dirty_application());
    let _ = fixture.menu_exit();
    assert!(fixture.pending_exit());
    let output = fixture.answer(true);
    assert_eq!(command_count(&output, egui::ViewportCommand::Close), 1);
    assert!(fixture.snapshot().session.is_none());
    assert!(fixture.host.project_ui.pending_dirty.is_none());
    assert_eq!(
        fixture.events(),
        [
            AppEvent(ApplicationEvent::CloseRequested),
            PrjEvent(ProjectEventKind::Closed),
            AppEvent(ApplicationEvent::Closing),
        ]
    );
}

#[test]
fn app_exit_ut_06_duplicate_while_waiting() {
    let mut fixture = Fixture::new(true, true, dirty_application());
    let before = fixture.snapshot();
    let output = fixture.frame(
        Some(egui::ViewportId::ROOT),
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
    assert_eq!(
        command_count(&output, egui::ViewportCommand::CancelClose),
        1
    );
    assert_waiting(&output);
    let output = fixture.native_exit();
    assert_eq!(
        command_count(&output, egui::ViewportCommand::CancelClose),
        1
    );
    assert_waiting(&output);
    assert_waiting(&fixture.menu_exit());
    assert!(fixture.pending_exit());
    assert_eq!(fixture.snapshot(), before);
    assert_eq!(
        fixture.events(),
        [AppEvent(ApplicationEvent::CloseRequested)]
    );
}

#[test]
fn app_exit_ut_07_authorized_native_close_is_not_intercepted() {
    let mut fixture = Fixture::new(true, true, Default::default());
    let output = fixture.menu_exit();
    assert_eq!(command_count(&output, egui::ViewportCommand::Close), 1);
    let expected = [
        AppEvent(ApplicationEvent::CloseRequested),
        PrjEvent(ProjectEventKind::Closed),
        AppEvent(ApplicationEvent::Closing),
    ];
    assert_eq!(fixture.events(), expected);
    let output = fixture.native_exit();
    assert_eq!(
        command_count(&output, egui::ViewportCommand::CancelClose),
        0
    );
    assert_waiting(&output);
    assert_waiting(&fixture.menu_exit());
    assert_eq!(fixture.events(), expected);
}

#[test]
fn app_exit_ut_08_preserve_other_pending_decisions() {
    for menu_exit in [false, true] {
        for decision in 0..3 {
            let mut fixture = Fixture::new(true, true, dirty_application());
            let before = fixture.snapshot();
            let root = ProjectContext::new("other-project");
            match decision {
                0 => {
                    fixture.host.project_ui.pending_dirty =
                        Some(PendingDirtyAction::Open(root.root().to_path_buf()));
                }
                1 => fixture.host.project_ui.pending_dirty = Some(PendingDirtyAction::Close),
                _ => {
                    fixture.host.project_ui.pending_open = Some((
                        root.clone(),
                        ProjectOpenResult {
                            project_file: before.metadata.clone().unwrap(),
                            framework_settings: FrameworkSettingsOpen::MissingUseDefaults,
                            pending_resource_operation: PendingResourceOperationOpen::None,
                            application_compatibility: ProjectDataCompatibility::Converted {
                                reason: None,
                                handled: false,
                            },
                            application_consistency: ProjectDataConsistency::Consistent,
                        },
                        true,
                    ));
                }
            }
            let pending_open = fixture.host.project_ui.pending_open.clone();
            let output = if menu_exit {
                fixture.menu_exit()
            } else {
                fixture.native_exit()
            };
            if !menu_exit {
                assert_eq!(
                    command_count(&output, egui::ViewportCommand::CancelClose),
                    1
                );
            }
            assert_waiting(&output);
            match decision {
                0 => assert!(matches!(
                    &fixture.host.project_ui.pending_dirty,
                    Some(PendingDirtyAction::Open(path)) if path == root.root()
                )),
                1 => assert!(matches!(
                    fixture.host.project_ui.pending_dirty,
                    Some(PendingDirtyAction::Close)
                )),
                _ => assert!(fixture.host.project_ui.pending_dirty.is_none()),
            }
            assert_eq!(fixture.host.project_ui.pending_open, pending_open);
            assert!(fixture.events().is_empty());
            assert_eq!(fixture.snapshot(), before);

            // Once the previous dialog is canceled, Exit is a new request.
            assert_waiting(&fixture.answer(false));
            assert!(fixture.host.project_ui.pending_dirty.is_none());
            assert!(fixture.host.project_ui.pending_open.is_none());
            assert_waiting(&fixture.menu_exit());
            assert!(fixture.pending_exit());
            assert_eq!(
                fixture.events(),
                [AppEvent(ApplicationEvent::CloseRequested)]
            );
            assert_eq!(fixture.snapshot(), before);
        }
    }
}
