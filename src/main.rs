#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod game;
mod app;
use app::NBackApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([700.0, 700.0])
            .with_min_inner_size([500.0, 500.0])
            .with_title("Brain Overclock — N-Back Training"),
        ..Default::default()
    };
    eframe::run_native("N-Back", options, Box::new(|cc| Ok(Box::new(NBackApp::new(cc)))))
}
