#![windows_subsystem = "windows"]

mod app;
mod discovery;
mod model;
mod storage;

use app::LaunchpadApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([980.0, 700.0])
            .with_min_inner_size([760.0, 560.0])
            .with_title("Launchpad"),
        ..Default::default()
    };

    eframe::run_native(
        "Launchpad",
        options,
        Box::new(|cc| Ok(Box::new(LaunchpadApp::new(cc)))),
    )
}
