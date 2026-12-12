#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod discovery;
mod model;
mod storage;

use app::LaunchpadApp;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([760.0, 620.0])
            .with_min_inner_size([540.0, 420.0])
            .with_title("Launchpad"),
        ..Default::default()
    };

    eframe::run_native(
        "Launchpad",
        options,
        Box::new(|cc| Ok(Box::new(LaunchpadApp::new(cc)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub async fn start() -> Result<(), wasm_bindgen::JsValue> {
    let runner = eframe::WebRunner::new();
    runner
        .start(
            "the_canvas_id",
            eframe::WebOptions::default(),
            Box::new(|cc| Ok(Box::new(LaunchpadApp::new(cc)))),
        )
        .await
}
