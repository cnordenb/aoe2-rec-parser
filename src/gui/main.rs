#![windows_subsystem = "windows"]

mod detail;
mod dialogs {
    pub mod help;
    pub mod icons;
    pub mod open;
    pub mod options;
    pub mod profile;
    pub mod progress;
    pub mod report;
}
mod list;
mod loader;
mod panel;
mod steam_ids;
mod window;

use aoe2_rec_parser::TITLE;
use winit::event_loop::{DeviceEvents, EventLoop};

fn main() -> eframe::Result {
    let viewport = eframe::egui::ViewportBuilder::default()
        .with_title(TITLE)
        .with_inner_size([1280.0, 720.0])
        .with_drag_and_drop(true)
        .with_icon(dialogs::icons::program());
    let options = eframe::NativeOptions { viewport, persist_window: true, ..Default::default() };
    let event_loop = EventLoop::<eframe::UserEvent>::with_user_event().build()?;
    event_loop.listen_device_events(DeviceEvents::Never);
    let mut app =
        eframe::create_native(TITLE, options, Box::new(|cc| Ok(Box::new(window::Window::new(cc)))), &event_loop);
    event_loop.run_app(&mut app)?;
    Ok(())
}
