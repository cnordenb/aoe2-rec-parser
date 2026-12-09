#![windows_subsystem = "windows"]

use aoe2_rec_parser::TITLE;
use aoe2_rec_parser::gui::{dialogs, window};
use winit::event_loop::{DeviceEvents, EventLoop};

fn main() -> eframe::Result {
    let event_loop = EventLoop::<eframe::UserEvent>::with_user_event().build()?;
    run(event_loop)
}

fn run(event_loop: EventLoop<eframe::UserEvent>) -> eframe::Result {
    let viewport = eframe::egui::ViewportBuilder::default()
        .with_title(TITLE)
        .with_inner_size([1280.0, 720.0])
        .with_drag_and_drop(true)
        .with_icon(dialogs::icons::program());
    let options = eframe::NativeOptions { viewport, persist_window: true, ..Default::default() };
    event_loop.listen_device_events(DeviceEvents::Never);
    let mut app =
        eframe::create_native(TITLE, options, Box::new(|cc| Ok(Box::new(window::Window::new(cc)))), &event_loop);
    Ok(event_loop.run_app(&mut app)?)
}
