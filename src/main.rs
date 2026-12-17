use eframe::{egui, Frame};
use eframe::egui::Ui;

fn main() -> eframe::Result<()> {
    let mut app_name = "Wakker v".to_owned();
    let version = env!("CARGO_PKG_VERSION");
    app_name.push_str(version);


    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
        ..Default::default()
    };
    eframe::run_native(
        app_name.as_str(),
        options,
        Box::new(|cc| {
            // This gives us image support:
            egui_extras::install_image_loaders(&cc.egui_ctx);

            Ok(Box::<WakkerApp>::default())
        })
    )
}


struct WakkerApp {
}

impl Default for WakkerApp {
    fn default() -> Self {
        Self {
        }
    }
}

impl eframe::App for WakkerApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.label("Keeps your laptop awake!");
            ui.label("Press the button when you no longer want to be kept awake.");

            if ui.button("Stop keeping it awake.").clicked() {
                println!("Clicked stop! Exiting.");
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    }
}