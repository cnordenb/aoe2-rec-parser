#![windows_subsystem = "windows"]

mod detail;
mod dialogs {
    pub mod options;
    pub mod profile;
}
mod list;
mod loader;
mod panel;
mod window;

use aoe2_rec_parser::TITLE;

fn main() -> eframe::Result {
    let viewport = eframe::egui::ViewportBuilder::default()
        .with_title(TITLE)
        .with_inner_size([1280.0, 720.0])
        .with_drag_and_drop(true);
    let options = eframe::NativeOptions { viewport, persist_window: true, ..Default::default() };
    eframe::run_native(TITLE, options, Box::new(|cc| Ok(Box::new(window::Window::new(cc)))))
}
