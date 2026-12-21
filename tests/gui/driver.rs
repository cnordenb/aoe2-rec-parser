#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use aoe2_rec_parser::gui::dialogs::options::Options;
use aoe2_rec_parser::{Asks, Net};
use aoe2_rec_parser::gui::window::Window;
use eframe::egui::{
    Context, DroppedFile, DroppedFileHandle, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Vec2,
    epaint::ClippedShape,
};

#[derive(Debug)]
struct Dropped(PathBuf);

impl DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|error| error.to_string())
    }
}

pub struct Driver {
    pub ctx: Context,
    pub window: Window,
    shapes: Vec<ClippedShape>,
    time: f64,
}

fn faded_in(shape: &Shape, wanted: &str) -> bool {
    match shape {
        Shape::Text(text) => text.galley.text() == wanted && text.fallback_color.a() < u8::MAX,
        Shape::Vec(shapes) => shapes.iter().any(|shape| faded_in(shape, wanted)),
        _ => false,
    }
}

fn texts_of(shape: &Shape, found: &mut Vec<(String, Rect)>) {
    match shape {
        Shape::Text(text) => found.push((text.galley.text().to_string(), text.visual_bounding_rect())),
        Shape::Vec(shapes) => shapes.iter().for_each(|shape| texts_of(shape, found)),
        _ => {}
    }
}

impl Driver {
    pub fn new() -> Self {
        Self::with(Options { duplicates: true, ..Options::default() })
    }

    pub fn with(options: Options) -> Self {
        Self::of(Window::with(options))
    }

    pub fn on(options: Options, make: fn() -> Asks, nap: fn(Duration)) -> Self {
        Self::of(Window::with(options).on(Net { make, nap, ..Net::default() }))
    }

    pub fn of(window: Window) -> Self {
        let mut driver = Self { ctx: Context::default(), window, shapes: Vec::new(), time: 0.0 };
        driver.frames(2);
        driver
    }

    pub fn frame_with(&mut self, events: Vec<Event>, dropped_files: Vec<DroppedFileHandle>) {
        let screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0)));
        self.time += 0.1;
        let time = Some(self.time);
        let input = RawInput { screen_rect, events, dropped_files, time, ..RawInput::default() };
        let window = &mut self.window;
        let mut output = self.ctx.run_ui(input, |ui| window.draw(ui));
        output.textures_delta.clear();
        self.shapes = output.shapes;
    }

    pub fn frames(&mut self, count: usize) {
        (0..count).for_each(|_| self.frame_with(Vec::new(), Vec::new()));
    }

    pub fn texts(&self) -> Vec<(String, Rect)> {
        let mut found = Vec::new();
        self.shapes.iter().for_each(|clipped| texts_of(&clipped.shape, &mut found));
        found
    }

    pub fn shows(&self, wanted: &str) -> bool {
        self.texts().iter().any(|(text, _)| text == wanted)
    }

    pub fn mentions(&self, wanted: &str) -> bool {
        self.texts().iter().any(|(text, _)| text.contains(wanted))
    }

    pub fn faded(&self, wanted: &str) -> bool {
        self.shapes.iter().any(|clipped| faded_in(&clipped.shape, wanted))
    }

    pub fn until(&mut self, met: impl Fn(&Self) -> bool) -> bool {
        (0..200).any(|_| {
            self.frames(1);
            std::thread::sleep(Duration::from_millis(10));
            met(self)
        })
    }

    pub fn place_of(&self, wanted: &str) -> Rect {
        let texts = self.texts();
        let found = texts.iter().find(|(text, _)| text == wanted);
        found.map(|(_, rect)| *rect).unwrap_or_else(|| panic!("{wanted} not shown"))
    }

    pub fn until_shown(&mut self, wanted: &str) -> bool {
        self.until(|driver| driver.shows(wanted))
    }

    pub fn drop_files(&mut self, paths: &[PathBuf]) {
        let dropped = paths.iter().map(|path| Arc::new(Dropped(path.clone())) as DroppedFileHandle);
        self.frame_with(Vec::new(), dropped.collect());
    }

    pub fn press(&mut self, key: Key, modifiers: Modifiers) {
        let event = Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers };
        self.frame_with(vec![event], Vec::new());
        self.frames(2);
    }

    pub fn click(&mut self, label: &str) {
        self.click_at(self.place_of(label).center());
    }

    pub fn drag(&mut self, from: Pos2, to: Pos2) {
        let press = |pos, pressed| {
            Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
        };
        self.frame_with(vec![Event::PointerMoved(from), press(from, true)], Vec::new());
        self.frame_with(vec![Event::PointerMoved(from + (to - from) / 2.0)], Vec::new());
        self.frame_with(vec![Event::PointerMoved(to)], Vec::new());
        self.frame_with(vec![press(to, false)], Vec::new());
        self.frames(5);
    }

    pub fn type_text(&mut self, text: &str) {
        self.frame_with(vec![Event::Text(String::from(text))], Vec::new());
        self.frames(3);
    }

    pub fn right_click(&mut self, label: &str) {
        self.press_at(self.place_of(label).center(), PointerButton::Secondary);
    }

    pub fn click_at(&mut self, pos: Pos2) {
        self.press_at(pos, PointerButton::Primary);
    }

    fn press_at(&mut self, pos: Pos2, button: PointerButton) {
        let press = |pressed| Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE };
        self.frame_with(vec![Event::PointerMoved(pos), press(true)], Vec::new());
        self.frame_with(vec![press(false)], Vec::new());
        self.frames(5);
    }
}
