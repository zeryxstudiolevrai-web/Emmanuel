#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod annotations;
mod api;
mod bible;
mod config;
mod crypto;
mod db;
mod editions;
mod erreur;
mod gui;
mod places;
mod reminders;
mod updater;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([520.0, 360.0])
            .with_min_inner_size([440.0, 300.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Emmanuel",
        options,
        Box::new(|_| Ok(Box::new(gui::EmmanuelApp::new()))),
    )
}
