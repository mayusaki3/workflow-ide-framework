use workflow_ide_framework::{
    Application, LayoutConfig, PanelDefinition, PanelKind,
    command::{CommandDefinition, MenuItemDefinition},
    controller_panel::{
        ControllerElement, ControllerElementKind, ControllerMode, ControllerModel, LineShape,
    },
    flow_editor::{FlowEdge, FlowModel, FlowNode, FlowPort, PortDirection},
    localization,
    logging::{self, LogLevel},
    project::ProjectContext,
    project_adapter::ApplicationProjectAdapter,
    project_panel::{ProjectPanelModel, ProjectPanelNode, ProvidedResource, ResourceProviderKind},
    project_resource::{ProjectDataCompatibility, ProjectDataConsistency},
    project_save::ApplicationSaveResult,
    property_panel::PropertyModel,
    resource_registry::ResourceRegistry,
    text_editor::TextDocument,
};

#[derive(Default)]
struct SampleProjectAdapter;

impl ApplicationProjectAdapter for SampleProjectAdapter {
    type Error = std::io::Error;

    /// This fixture or sample has no editable Application payload to activate.
    fn open_project_data(
        &mut self,
        _project_root: &ProjectContext,
        _data_context: &ProjectContext,
        _stored_data_version: Option<&str>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn initialize_project(&mut self, context: &ProjectContext) -> Result<(), Self::Error> {
        std::fs::create_dir_all(context.application_directory())
    }

    fn inspect_project_data(
        &mut self,
        _context: &ProjectContext,
        _stored_data_version: Option<&str>,
    ) -> Result<ProjectDataCompatibility, Self::Error> {
        Ok(ProjectDataCompatibility::Compatible)
    }

    fn check_project_consistency(
        &mut self,
        _context: &ProjectContext,
    ) -> Result<ProjectDataConsistency, Self::Error> {
        Ok(ProjectDataConsistency::Consistent)
    }

    fn save_project_data(
        &mut self,
        context: &ProjectContext,
        save_id: &str,
    ) -> Result<ApplicationSaveResult, Self::Error> {
        std::fs::create_dir_all(context.application_directory())?;
        std::fs::write(
            context.application_directory().join("sample.txt"),
            format!("sample project data\\nsave_id={save_id}\\n"),
        )?;
        Ok(ApplicationSaveResult {
            data_version: Some("1".into()),
        })
    }

    fn save_project_data_as(
        &mut self,
        _source: Option<&ProjectContext>,
        destination: &ProjectContext,
        save_id: &str,
    ) -> Result<ApplicationSaveResult, Self::Error> {
        self.save_project_data(destination, save_id)
    }
}

fn main() -> eframe::Result<()> {
    let project_panel = ProjectPanelModel {
        roots: vec![
            ProjectPanelNode::logical("project", "サンプルプロジェクト / Sample Project")
                .child(ProjectPanelNode::logical("workflow", "Workflow"))
                .child(ProjectPanelNode::resources(
                    "resources",
                    "Resources",
                    [
                        ResourceProviderKind::Framework,
                        ResourceProviderKind::Application,
                        ResourceProviderKind::Project,
                    ],
                )),
        ],
        framework_resources: vec![ProvidedResource::new(
            "framework-theme-sakura",
            "Sakura Theme",
            "themes/sakura.toml",
            ResourceProviderKind::Framework,
        )],
        application_resources: vec![ProvidedResource::new(
            "sample-controller-image",
            "Controller Image",
            "images/controller.png",
            ResourceProviderKind::Application,
        )],
    };
    let project = project_panel.tree(&ResourceRegistry::default());

    let base = FlowNode::new("base", "ベース / base_link", [70.0, 100.0]).port(FlowPort::new(
        "child",
        "child",
        PortDirection::Output,
    ));
    let joint = FlowNode::new("joint", "肩関節 / shoulder_joint", [330.0, 100.0])
        .port(FlowPort::new("parent", "parent", PortDirection::Input))
        .port(FlowPort::new("child", "child", PortDirection::Output));
    let arm = FlowNode::new("arm", "アーム / arm_link", [590.0, 100.0]).port(FlowPort::new(
        "parent",
        "parent",
        PortDirection::Input,
    ));

    let flow = FlowModel {
        nodes: vec![base, joint, arm],
        edges: vec![
            FlowEdge::new("edge-base-joint", "base", "child", "joint", "parent"),
            FlowEdge::new("edge-joint-arm", "joint", "child", "arm", "parent"),
        ],
        selected_node_id: None,
        selected_edge_id: None,
        pending_connection: None,
        pan: eframe::egui::Vec2::ZERO,
        zoom: 1.0,
    };

    let controller = ControllerModel {
        mode: ControllerMode::Operate,
        canvas_size: [820.0, 520.0],
        background: [30, 30, 30, 255],
        selected_id: None,
        elements: vec![
            ControllerElement::new(
                "title",
                "タイトル",
                [30.0, 25.0],
                [260.0, 32.0],
                ControllerElementKind::Label {
                    text: "ロボット操作パネル".into(),
                },
            ),
            ControllerElement::new(
                "separator",
                "区切り線",
                [30.0, 70.0],
                [500.0, 2.0],
                ControllerElementKind::Line {
                    to: [530.0, 70.0],
                    width: 2.0,
                    shape: LineShape::Line,
                },
            ),
            ControllerElement::new(
                "forward",
                "前進",
                [40.0, 105.0],
                [110.0, 40.0],
                ControllerElementKind::Button {
                    text: "前進".into(),
                    image_source: None,
                },
            ),
            ControllerElement::new(
                "speed",
                "速度",
                [40.0, 170.0],
                [240.0, 36.0],
                ControllerElementKind::Slider {
                    value: 0.5,
                    min: 0.0,
                    max: 1.0,
                },
            ),
            ControllerElement::new(
                "stick",
                "移動",
                [330.0, 105.0],
                [150.0, 150.0],
                ControllerElementKind::Joystick {
                    value: [0.0, 0.0],
                    return_to_center: true,
                },
            ),
        ],
    };

    Application::new("org.workflow-ide-framework.sample", "Workflow IDE Framework Sample Application")
        .user_config_directory_name("WorkflowIDESample")
        .version(env!("CARGO_PKG_VERSION"))
        // Diagnostic-only commands for validating operation-scoped log dialogs.
        .command(CommandDefinition::new("sample.dialog_warning", "Warning", || {
            let capture = logging::dialog_on_key("sample.dialog.title.warning");
            {
                let _entered = capture.span().enter();
                tracing::info!("informational message should not appear in dialog");
                tracing::warn!("sample.dialog.message.warning");
            }
            capture.finish();
        }))
        .menu_item(MenuItemDefinition::custom(
            "sample.dialog_tests", "Log Dialog Tests", "sample.dialog_warning",
        ).menu_before("menu.help"))
        .command(CommandDefinition::new("sample.dialog_error", "Error", || {
            let capture = logging::dialog_on_key("sample.dialog.title.error");
            {
                let _entered = capture.span().enter();
                tracing::error!("sample.dialog.message.error");
            }
            capture.finish();
        }))
        .menu_item(MenuItemDefinition::custom(
            "sample.dialog_tests", "Log Dialog Tests", "sample.dialog_error",
        ))
        .command(CommandDefinition::new("sample.dialog_background", "Background Error", || {
            let capture = logging::dialog_on_key("sample.dialog.title.background");
            let span = capture.span().clone();
            let dispatcher = tracing::dispatcher::get_default(|dispatcher| dispatcher.clone());
            std::thread::spawn(move || {
                let _subscriber_guard = tracing::dispatcher::set_default(&dispatcher);
                {
                    let _entered = span.enter();
                    tracing::error!("sample.dialog.message.background");
                }
                capture.finish();
            });
        }))
        .menu_item(MenuItemDefinition::custom(
            "sample.dialog_tests", "Log Dialog Tests", "sample.dialog_background",
        ))
        .command(CommandDefinition::new("sample.dialog_multiple", "Multiple Messages", || {
            let capture = logging::dialog_on_key("sample.dialog.title.multiple");
            {
                let _entered = capture.span().enter();
                tracing::warn!("sample.dialog.message.first_warning");
                tracing::error!("sample.dialog.message.multiple_error");
                tracing::warn!("sample.dialog.message.second_warning");
            }
            capture.finish();
        }))
        .menu_item(MenuItemDefinition::custom(
            "sample.dialog_tests", "Log Dialog Tests", "sample.dialog_multiple",
        ))
        .command(CommandDefinition::new("sample.dialog_separate", "Separate Operations", || {
            let first = logging::dialog_on("Sample Operation A");
            let second = logging::dialog_on("Sample Operation B");
            {
                let _entered = first.span().enter();
                tracing::warn!("sample.dialog.message.operation_a");
            }
            {
                let _entered = second.span().enter();
                tracing::error!("sample.dialog.message.operation_b");
            }
            first.finish();
            second.finish();
        }))
        .menu_item(MenuItemDefinition::custom(
            "sample.dialog_tests", "Log Dialog Tests", "sample.dialog_separate",
        ))
        .command(CommandDefinition::new("sample.dialog_clean", "No Warning", || {
            let capture = logging::dialog_on("Sample Clean Operation");
            {
                let _entered = capture.span().enter();
                tracing::info!("clean operation: no dialog expected");
            }
            capture.finish();
        }))
        .menu_item(MenuItemDefinition::custom(
            "sample.dialog_tests", "Log Dialog Tests", "sample.dialog_clean",
        ))
        // MENU-I18N-002: verify labels change with the Language panel.
        .command(CommandDefinition::new("sample.i18n_probe", "Probe", || {
            tracing::info!("sample localized menu command invoked");
        }).label_key("sample.menu.i18n_probe"))
        .menu_item(MenuItemDefinition::custom_key(
            "sample.i18n", "sample.menu.i18n_title", "sample.i18n_probe",
        ).access_key('T').menu_before("menu.help"))
        // MENU-EXT-003C: top-level After and unknown-anchor fallback.
        .command(CommandDefinition::new("sample.top_after_file", "Run After File", || {
            tracing::info!("sample top-level menu after File invoked");
        }))
        .menu_item(MenuItemDefinition::custom(
            "sample.top_after_file_menu", "After File", "sample.top_after_file",
        ).menu_after("menu.file"))
        .command(CommandDefinition::new("sample.top_missing_anchor", "Run Missing Anchor", || {
            tracing::info!("sample top-level menu fallback invoked");
        }))
        .menu_item(MenuItemDefinition::custom(
            "sample.top_missing_anchor_menu", "Missing Anchor", "sample.top_missing_anchor",
        ).menu_after("menu.not_registered"))
        // MENU-EXT-002B: visual placement checks in File and Help.
        .command(CommandDefinition::new("sample.menu_before_save", "Before Save", || {
            tracing::info!("sample menu item before Save");
        }))
        .menu_item(MenuItemDefinition::file("sample.menu_before_save").before("file.save"))
        .command(CommandDefinition::new("sample.menu_after_save", "After Save", || {
            tracing::info!("sample menu item after Save");
        }))
        .menu_item(MenuItemDefinition::file("sample.menu_after_save").after("file.save"))
        .command(CommandDefinition::new("sample.menu_after_consumer", "After Consumer", || {
            tracing::info!("sample menu item after consumer command");
        }))
        .menu_item(MenuItemDefinition::file("sample.menu_after_consumer").after("sample.menu_after_save"))
        .command(CommandDefinition::new("sample.menu_unknown_anchor", "Missing Anchor Fallback", || {
            tracing::info!("sample menu item with unknown anchor");
        }))
        .menu_item(MenuItemDefinition::file("sample.menu_unknown_anchor").after("file.not_registered"))
        .command(CommandDefinition::new("sample.menu_before_about", "Before About", || {
            tracing::info!("sample menu item before About");
        }))
        .menu_item(MenuItemDefinition::help("sample.menu_before_about").before("help.about"))
        .about_renderer(|ctx, framework, open| {
            let mut window_open = *open;
            eframe::egui::Window::new(localization::text("sample.about.title"))
                .open(&mut window_open)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.heading(localization::text("sample.about.title"));
                    ui.label(format!("{}: {}", localization::text("sample.about.application_version"), env!("CARGO_PKG_VERSION")));
                    ui.label(localization::text("sample.about.description"));
                    ui.separator();
                    ui.label(format!("{}: {}", localization::text("sample.about.framework"), framework.name));
                    ui.label(format!("{}: {}", localization::text("sample.about.framework_version"), framework.version));
                });
            *open = window_open;
        })
        .project_properties_renderer(|ctx, mode, project, open, commit| {
            let mut window_open = *open;
            let mut cancel_properties = false;
            eframe::egui::Window::new("Sample Project Properties")
                .open(&mut window_open)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label("Project name");
                    ui.text_edit_singleline(&mut project.name);
                    ui.label("Description");
                    ui.text_edit_multiline(&mut project.description);
                    ui.separator();
                    ui.label("Sample Application settings");
                    ui.weak("Application-specific properties are owned and rendered by the Application.");
                    ui.horizontal(|ui| {
                        let label = if mode == workflow_ide_framework::ProjectPropertiesMode::Create { "Create" } else { "OK" };
                        if ui.add_enabled(!project.name.trim().is_empty(), eframe::egui::Button::new(label)).clicked() { *commit = true; }
                        if ui.button("Cancel").clicked() { cancel_properties = true; }
                    });
                });
            if cancel_properties { window_open = false; }
            *open = window_open;
        })
        .font_path("assets/fonts/default/NotoSansCJK-Regular.ttc")
        .localization_resources("examples/resources/locales")
        .log_level(LogLevel::Debug)
        .project_adapter(SampleProjectAdapter)
        .panel(PanelDefinition::new("project", "sample.panel.project", PanelKind::StandardUi))
        .panel(PanelDefinition::new("flow", "sample.panel.flow", PanelKind::StandardUi))
        .panel(PanelDefinition::new("controller", "sample.panel.controller", PanelKind::StandardUi))
        .panel(PanelDefinition::new("properties", "sample.panel.properties", PanelKind::StandardUi))
        .panel(PanelDefinition::new("text-editor", "sample.panel.text_editor", PanelKind::StandardUi))
        .panel(PanelDefinition::new("logs", "sample.panel.logs", PanelKind::StandardUi))
        .layout(
            LayoutConfig::new(["flow", "controller", "text-editor"])
                .split_left("flow", 0.20, ["project"])
                .split_right("flow", 0.25, ["properties"])
                .split_below("flow", 0.72, ["logs"])
                .selected("flow"),
        )
        .tree_viewer_panel("project", project)
        .flow_editor_panel("flow", flow)
        .controller_panel("controller", controller)
        .property_panel("properties", PropertyModel::default())
        .link_flow_properties("flow", "properties")
        .link_controller_properties("controller", "properties")
        .text_editor_panel(
            "text-editor",
            TextDocument::new(
                "sample-document",
                "sample.toml",
                "# Workflow IDE Framework Sample\n\n[application]\nname = \"サンプルアプリ\"\nenabled = true\n",
            ).language_hint("TOML"),
        )
        .log_viewer_panel("logs")
        .language_settings_panel()
        .theme_settings_panel()
        .run()
}
