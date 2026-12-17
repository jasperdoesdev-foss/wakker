use eframe::{egui, Frame};
use eframe::egui::Ui;
use keepawake::{Builder, KeepAwake, Result as KeepAwayResult};

const APP_NAME: &str = "Wakker";
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> eframe::Result<()> {
    let mut header = format!("{APP_NAME} v");
    header.push_str(VERSION);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
        ..Default::default()
    };
    eframe::run_native(
        header.as_str(),
        options,
        Box::new(|cc| {
            // This gives us image support:
            egui_extras::install_image_loaders(&cc.egui_ctx);

            Ok(Box::<WakkerApp>::default())
        })
    )
}


// -------------------------------------------------------------------------------------------------
// App definitions
// -------------------------------------------------------------------------------------------------


struct WakkerApp {
    name: String,
    guard: Option<KeepAwake>,
    error: Option<String>,
}

impl Default for WakkerApp {
    fn default() -> Self {
        let mut app = Self {
            name: APP_NAME.to_owned(),
            guard: None,
            error: None,
        };

        app.start_blocking();
        app
    }
}

impl WakkerApp {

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
            // Header text
            ui.heading("W A K K E R");

            // Check if blocking succeeded
            if self.error.is_none() {
                // Blocking succeeded, show success!
                ui.label("Keeps your laptop awake!");
                ui.image("file://assets/images/sleepless.gif");
                ui.label("Press the button when you no longer want to be kept awake.");
            } else {
                // Blocking failed, show the error.
                ui.label(self.error.as_ref().unwrap());
            }

            if ui.button("Stop").clicked() {
                self.stop_blocking();
                if self.guard.is_none() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        });
    }
}


// -------------------------------------------------------------------------------------------------
// KeepAwake functionality
// -------------------------------------------------------------------------------------------------


fn build_keep_awake(app_name: String) -> KeepAwayResult<KeepAwake> {
    let reason = format!("Requested by user app {app_name}");
    Builder::default()
        .app_name(app_name)
        .display(true)
        .idle(true)
        .sleep(true)
        .reason(reason)
        .create()
}
