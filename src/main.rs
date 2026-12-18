use eframe::{egui, Frame};
use eframe::egui::Ui;
use keepawake::{Builder, KeepAwake, Result as KeepAwayResult};

const APP_NAME: &str = "Wakker";
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Set an ID so it can be linked to the desktop application via StartupWMClass in wakker.desktop
const APP_ID: &str = "wakker";

/// Bake the images into the binary
const ICON_PNG: &[u8] = include_bytes!("../assets/icons/256x256/wakker.png");
const BACKGROUND_GIF: egui::ImageSource = egui::include_image!("../assets/images/sleepless.gif");

fn main() -> eframe::Result<()> {
    let header = format!("{APP_NAME} v{VERSION}");

    // Define a viewport with an app id
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([480.0, 650.0])
        .with_app_id(APP_ID);

    // Add icon to the window
    match eframe::icon_data::from_png_bytes(ICON_PNG) {
        Ok(icon) => viewport = viewport.with_icon(icon),
        Err(err) => eprintln!("Could not load the window icon: {err}"),
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        header.as_str(),
        options,
        Box::new(|cc| {
            // This gives us image support:
            egui_extras::install_image_loaders(&cc.egui_ctx);

            Ok(Box::new(WakkerApp::new()))
        })
    )
}


fn build_keep_awake(app_name: String) -> KeepAwayResult<KeepAwake> {
    let reason = format!("Requested by user's app {app_name}");
    Builder::default()
        .app_name(app_name)
        .app_reverse_domain("io.github.jasperdoesdev-foss.wakker")
        .display(true)
        .idle(true)
        .sleep(true)
        .reason(reason)
        .create()
}

// -------------------------------------------------------------------------------------------------
// App definitions
// -------------------------------------------------------------------------------------------------


struct WakkerApp {
    name: String,
    title: String,
    guard: Option<KeepAwake>,
    error: Option<String>,
}

impl WakkerApp {

    fn new() -> Self {
        let mut app = Self {
            name: APP_NAME.to_owned(),
            title: get_title_from_name(APP_NAME),
            guard: None,
            error: None,
        };

        app.start_blocking();
        app
    }

    fn start_blocking(&mut self) {
        match build_keep_awake(self.name.to_string()) {
            Ok(keep_awake) => {self.guard = Some(keep_awake);}
            Err(err) => {self.error = Some(err.to_string());}
        }
    }

    fn stop_blocking(&mut self) {
        self.guard.take();
    }
}

impl eframe::App for WakkerApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered_justified( |ui| {
                // Header text
                display_header(self, ui);

                // Main body; an error message if there is one, otherwise text + gif
                display_body(self, ui);

                ui.add_space(10.0);
                ui.separator();

                // Show the button
                display_button(self, ui);
            });

            if ui.ctx().input(|i| {
                i.key_pressed(egui::Key::Space)
                    || i.key_pressed(egui::Key::Escape)
                    || i.key_pressed(egui::Key::Enter)
                    || i.key_pressed(egui::Key::Q)
            }) {
                // Fires when [SPACE | ESCAPE | ENTER | Q] is pressed
                stop(self, ui);
            }
        });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.stop_blocking()
    }
}


fn stop(app: &mut WakkerApp, ui: &mut Ui) {
    app.stop_blocking();
    debug_assert!(app.guard.is_none());
    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
}


fn get_title_from_name(name: &str) -> String {
    let mut header: String = String::new();
    for c in name.chars() {
        header.extend(c.to_uppercase());
        header.push(' ');
    }
    header.trim_end().to_string()
}

// -------------------------------------------------------------------------------------------------
// UI
// -------------------------------------------------------------------------------------------------

fn display_header(app: &WakkerApp, ui: &mut Ui) {
    let rich_header = egui::RichText::new(app.title.to_string()).size(64.0);

    ui.heading(rich_header);
}


fn display_body(app: &WakkerApp, ui: &mut Ui) {
    if let Some(err) = &app.error {
        // Blocking failed, show the error.
        ui.label(err);
    } else {
        // Blocking succeeded, show success!
        ui.image(BACKGROUND_GIF);
        ui.label("Keeps your laptop awake!");
        ui.label("Press the button when you no longer want to be kept awake.");
    }
}


fn display_button(app: &mut WakkerApp, ui: &mut Ui) {
    let button_text = egui::RichText::new("Stop").size(24.0);
    let button = egui::Button::new(button_text);

    if ui.add(button).clicked() {
        stop(app, ui);
    }
}
