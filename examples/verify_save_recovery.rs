//! SR-UI-03 manual verification fixture. Uses only the public Consumer APIs.
//! The framework, not this example, owns watching, refresh and recovery.

use std::{
    cell::{Cell, RefCell},
    fs, io,
    path::PathBuf,
    rc::Rc,
};
use workflow_ide_framework::{
    Application, LayoutConfig, PanelDefinition, PanelKind,
    command::{CommandDefinition, MenuItemDefinition},
    logging::LogLevel,
    project::ProjectContext,
    project_adapter::ApplicationProjectAdapter,
    project_event::ProjectEventKind,
    project_panel_api::{
        AppPanelAction, AppPanelActionResult, AppPanelNode, AppPanelNodeKind,
        ApplicationProjectPanelProvider, DirectoryFilter,
    },
    project_resource::{
        ProjectDataCompatibility, ProjectDataConsistency, ResourceReference, ResourceScope,
    },
    project_save::ApplicationSaveResult,
    status::{StatusHandle, StatusItem},
};

#[path = "verify_save_recovery/open_decision_probe.rs"]
mod open_decision_probe;

const PAYLOAD: &str = "payload.txt";
const REGISTERED: &str = "registered.txt";
const PANEL: &str = "verify.resources";

#[derive(Clone, Copy)]
enum RegistryRequest {
    Register,
    Inspect,
}

/// Shared Application-owned state; no Framework state is synthesized here.
struct ProbeState {
    payload: String,
    root: Option<PathBuf>,
    fail_open: bool,
    open_attempts: u64,
    open_successes: u64,
    registry_request: Option<RegistryRequest>,
}

impl Default for ProbeState {
    fn default() -> Self {
        Self {
            payload: "initial".into(),
            root: None,
            fail_open: false,
            open_attempts: 0,
            open_successes: 0,
            registry_request: None,
        }
    }
}

type SharedState = Rc<RefCell<ProbeState>>;

/// Display the actual Application payload and adapter counters.
fn show_state(state: &ProbeState, status: &StatusHandle) {
    status
        .set_value("payload", state.payload.clone())
        .expect("payload status");
    status
        .set_value(
            "open",
            format!("{}/{}", state.open_successes, state.open_attempts),
        )
        .expect("open status");
    status
        .set_value("failure", if state.fail_open { "ON" } else { "OFF" })
        .expect("failure status");
}

/// Read a single ordinary-storage payload without changing the active state.
fn read_payload(context: &ProjectContext) -> io::Result<String> {
    let value = fs::read_to_string(context.application_directory().join(PAYLOAD))?;
    if value.trim().is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "empty payload"));
    }
    Ok(value)
}

struct ProbeAdapter {
    state: SharedState,
    status: StatusHandle,
}

impl ApplicationProjectAdapter for ProbeAdapter {
    type Error = io::Error;

    /// Initialize a new unsaved project without touching storage.
    fn initialize_unsaved_project(&mut self) -> io::Result<()> {
        let mut state = self.state.borrow_mut();
        state.payload = "initial".into();
        state.registry_request = None;
        show_state(&state, &self.status);
        Ok(())
    }

    /// Initialize a stored project if the Framework selects that policy.
    fn initialize_project(&mut self, context: &ProjectContext) -> io::Result<()> {
        fs::create_dir_all(context.application_directory())?;
        self.initialize_unsaved_project()
    }

    /// Inspection is intentionally read-only, including with fault injection enabled.
    fn inspect_project_data(
        &mut self,
        context: &ProjectContext,
        _stored_data_version: Option<&str>,
    ) -> io::Result<ProjectDataCompatibility> {
        println!("SR-UI-03 INSPECT root={:?}", context.root());
        read_payload(context)?;
        open_decision_probe::inspect_compatibility(context)
    }

    /// Verify readable, nonempty payload before activation.
    fn check_project_consistency(
        &mut self,
        context: &ProjectContext,
    ) -> io::Result<ProjectDataConsistency> {
        println!("SR-UI-03 CHECK root={:?}", context.root());
        read_payload(context)?;
        open_decision_probe::check_consistency(context)
    }

    /// Count attempts; replace active payload only after a successful read.
    /// Injected failure precedes every mutation of the active payload.
    fn open_project_data(
        &mut self,
        project_root: &ProjectContext,
        data_context: &ProjectContext,
        _stored_data_version: Option<&str>,
    ) -> io::Result<()> {
        let mut state = self.state.borrow_mut();
        state.open_attempts += 1;
        show_state(&state, &self.status);
        println!(
            "SR-UI-03 OPEN_ATTEMPT count={} root={:?} old_payload={:?}",
            state.open_attempts,
            project_root.root(),
            state.payload
        );
        if state.fail_open {
            println!("SR-UI-03 OPEN_FAILED injected");
            return Err(io::Error::other("SR-UI-03 injected activation failure"));
        }
        let value = match read_payload(data_context) {
            Ok(value) => value,
            Err(error) => {
                println!("SR-UI-03 OPEN_FAILED {error}");
                return Err(error);
            }
        };
        state.payload = value;
        state.open_successes += 1;
        show_state(&state, &self.status);
        println!(
            "SR-UI-03 OPEN_SUCCESS count={} payload={:?}",
            state.open_successes, state.payload
        );
        Ok(())
    }

    /// Persist the Application payload only. Shared Resource files are not edited here.
    fn save_project_data(
        &mut self,
        context: &ProjectContext,
        _save_id: &str,
    ) -> io::Result<ApplicationSaveResult> {
        fs::create_dir_all(context.application_directory())?;
        let state = self.state.borrow();
        fs::write(
            context.application_directory().join(PAYLOAD),
            state.payload.as_bytes(),
        )?;
        println!(
            "SR-UI-03 SAVE root={:?} payload={:?}",
            context.root(),
            state.payload
        );
        Ok(ApplicationSaveResult { data_version: None })
    }

    /// Save As uses the same Application payload writer.
    fn save_project_data_as(
        &mut self,
        _source: Option<&ProjectContext>,
        destination: &ProjectContext,
        save_id: &str,
    ) -> io::Result<ApplicationSaveResult> {
        self.save_project_data(destination, save_id)
    }
}

/// Fixed mount; count actual Host requests without requesting refresh ourselves.
struct ProbeProvider {
    snapshots: Cell<u64>,
}

impl ApplicationProjectPanelProvider for ProbeProvider {
    fn project_panel_roots(&self, project: &ProjectContext) -> Vec<AppPanelNode> {
        let count = self.snapshots.get() + 1;
        self.snapshots.set(count);
        println!(
            "SR-UI-03 PANEL_REQUEST count={count} root={:?}",
            project.root()
        );
        vec![AppPanelNode {
            id: "resources".into(),
            label: "resources".into(),
            kind: AppPanelNodeKind::Directory {
                relative_path: PathBuf::from("resources"),
                filter: DirectoryFilter::default(),
            },
            children: Vec::new(),
        }]
    }

    /// No action triggers recovery or refresh in the fixture.
    fn handle_project_panel_action(
        &mut self,
        _project: &ProjectContext,
        _action: AppPanelAction,
    ) -> AppPanelActionResult {
        AppPanelActionResult::NotHandled
    }
}

/// Put a verification-only command in the Verify menu.
fn add_command(
    app: Application,
    id: &str,
    label: &str,
    callback: impl FnMut() + 'static,
) -> Application {
    app.command(CommandDefinition::new(id, label, callback).requires_stored_project())
        .menu_item(MenuItemDefinition::custom("verify", "Verify", id).requires_stored_project())
}

fn main() -> eframe::Result<()> {
    let state = Rc::new(RefCell::new(ProbeState::default()));
    let app = Application::new(
        "org.workflow-ide-framework.verify-save-recovery",
        "SAVE-RECOVERY Verification",
    )
    .version(env!("CARGO_PKG_VERSION"))
    .log_level(LogLevel::Debug)
    .status_item(StatusItem::new("payload", "Payload", "initial"))
    .status_item(StatusItem::new("open", "Open success/attempt", "0/0"))
    .status_item(StatusItem::new("failure", "Fail Open", "OFF"))
    .status_item(StatusItem::new("registry", "Registry", "-"))
    .panel(PanelDefinition::new(
        PANEL,
        "resources",
        PanelKind::StandardUi,
    ))
    .layout(LayoutConfig::new([PANEL]))
    .application_project_panel(
        PANEL,
        ProbeProvider {
            snapshots: Cell::new(0),
        },
    );
    let status = app.status_handle();
    let unsaved = app.unsaved_notification();
    let mut app = app.project_adapter(ProbeAdapter {
        state: Rc::clone(&state),
        status: status.clone(),
    });

    // Use explicit commands to prepare saved and unsaved payloads.
    for (id, value) in [
        ("verify.saved_a", "saved-A"),
        ("verify.saved_b", "saved-B"),
        ("verify.dirty_a", "dirty-A"),
    ] {
        let state = Rc::clone(&state);
        let status = status.clone();
        let unsaved = unsaved.clone();
        app = add_command(app, id, value, move || {
            let mut state = state.borrow_mut();
            if state.payload != value {
                state.payload = value.into();
                unsaved.mark_unsaved();
                show_state(&state, &status);
                println!("SR-UI-03 EDIT payload={value}");
            }
        });
    }

    let failure_state = Rc::clone(&state);
    let failure_status = status.clone();
    app = add_command(app, "verify.fail_open", "Toggle Open failure", move || {
        let mut state = failure_state.borrow_mut();
        state.fail_open = !state.fail_open;
        show_state(&state, &failure_status);
        println!("SR-UI-03 FAIL_OPEN enabled={}", state.fail_open);
    });

    // Registry modifications are requested only by a user command.
    let register_state = Rc::clone(&state);
    app = add_command(app, "verify.register", "Register resource", move || {
        register_state.borrow_mut().registry_request = Some(RegistryRequest::Register);
    });
    let inspect_state = Rc::clone(&state);
    app = add_command(app, "verify.inspect", "Inspect registry", move || {
        inspect_state.borrow_mut().registry_request = Some(RegistryRequest::Inspect);
    });

    let registry_state = Rc::clone(&state);
    let registry_status = status.clone();
    app = app.on_registry_access(move |registry| {
        let mut state = registry_state.borrow_mut();
        let Some(request) = state.registry_request.take() else {
            return;
        };
        // Project-scoped paths are relative to the shared resources directory.
        let reference = ResourceReference::new(ResourceScope::Project, REGISTERED)
            .expect("valid verification reference");
        if matches!(request, RegistryRequest::Register) {
            let Some(root) = state.root.as_ref() else {
                println!("SR-UI-03 REGISTER_FAILED no stored root");
                return;
            };
            if !root.join("resources").join(REGISTERED).is_file() {
                println!("SR-UI-03 REGISTER_FAILED create resources/registered.txt first");
                return;
            }
            match registry.register(reference.clone()) {
                Ok(id) => println!("SR-UI-03 REGISTER id={id}"),
                Err(error) => println!("SR-UI-03 REGISTER_FAILED {error}"),
            }
        }
        let value = if let Some(entry) = registry.find_by_reference(&reference) {
            let same = registry.find_by_id(&entry.resource_id) == Some(entry);
            println!(
                "SR-UI-03 REGISTRY root={:?} id={} reference={:?} id_lookup_matches={same}",
                state.root, entry.resource_id, entry.reference
            );
            entry.resource_id.clone()
        } else {
            println!("SR-UI-03 REGISTRY root={:?} missing", state.root);
            "missing".into()
        };
        registry_status
            .set_value("registry", value)
            .expect("registry status");
    });

    // Observe the actual Framework lifecycle. The Registry read on the next
    // frame is observational, never a registration or refresh request.
    let event_state = Rc::clone(&state);
    let event_status = status.clone();
    app.on_project_event(move |event| {
        let mut state = event_state.borrow_mut();
        match event.kind {
            ProjectEventKind::Created | ProjectEventKind::Opened | ProjectEventKind::SavedAs => {
                state.root = event.root.clone();
                state.registry_request = event.root.as_ref().map(|_| RegistryRequest::Inspect);
            }
            ProjectEventKind::Closed => {
                state.root = None;
                state.registry_request = None;
                event_status
                    .set_value("registry", "-")
                    .expect("registry status");
            }
            ProjectEventKind::Saved | ProjectEventKind::CloseRequested => {}
        }
        println!(
            "SR-UI-03 PROJECT_EVENT kind={:?} root={:?} name={:?} payload={:?} open={}/{}",
            event.kind,
            event.root,
            event.name,
            state.payload,
            state.open_successes,
            state.open_attempts
        );
    })
    .on_application_event(|event| println!("SR-UI-03 APPLICATION_EVENT kind={event:?}"))
    .run()
}

#[cfg(test)]
#[path = "verify_save_recovery/open_decision_probe_tests.rs"]
mod open_decision_probe_tests;
