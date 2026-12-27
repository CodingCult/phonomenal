#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

use eframe::egui;

fn main() -> eframe::Result {
    env_logger::init(); // Log to stderr (if you run with `RUST_LOG=debug`).

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
        ..Default::default()
    };

    // Our application state:
    let mut count = 42;

    eframe::run_ui_native("phonomenal", options, move |ui, _frame| {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("A phonomenal application!");
            ui.add(egui::Slider::new(&mut count, 0..=120).text("count"));
            ui.horizontal(|ui| {
                if ui.button("Decrement").clicked() {
                    count -= 1;
                }
                if ui.button("Increment").clicked() {
                    count += 1;
                }
            });
            ui.label(format!("The count is {count}"));
        });
    })
}
