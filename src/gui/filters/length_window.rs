use crate::LengthFilter;
use eframe::egui::{self, Context, Sense, Ui};

const RAIL: egui::Vec2 = egui::vec2(320.0, 20.0);
const KNOB: f32 = 7.0;
const FIELD_WIDTH: f32 = 80.0;
const WIDTH: f32 = 520.0;

#[derive(Default)]
pub struct FilterWindow {
    pub open: bool,
    texts: [String; 2],
}

fn field(ui: &mut Ui, text: &mut String, value: String) -> Option<String> {
    let response = ui.add(egui::TextEdit::singleline(text).desired_width(FIELD_WIDTH));
    if response.changed() {
        return Some(text.clone());
    }
    if !response.has_focus() {
        *text = value;
    }
    None
}

fn slider(ui: &mut Ui, filter: &mut LengthFilter) {
    let (rail, response) = ui.allocate_exact_size(RAIL, Sense::click_and_drag());
    let knobs = filter.fractions().map(|fraction| rail.left() + rail.width() * fraction);
    if let Some(pointer) = response.interact_pointer_pos() {
        let seconds = LengthFilter::seconds_at((pointer.x - rail.left()) / rail.width());
        let left_nearer = (pointer.x - knobs[0]).abs() <= (pointer.x - knobs[1]).abs();
        if left_nearer { filter.set_min(seconds) } else { filter.set_max(seconds) }
    }
    let (line, fill) = (ui.visuals().widgets.inactive.bg_stroke, ui.visuals().widgets.active.bg_fill);
    ui.painter().hline(rail.x_range(), rail.center().y, line);
    for x in knobs {
        ui.painter().circle_filled(egui::pos2(x, rail.center().y), KNOB, fill);
    }
}

fn row(ui: &mut Ui, state: &mut FilterWindow, filter: &mut LengthFilter) {
    let [min, max] = &mut state.texts;
    if let Some(typed) = field(ui, min, filter.min_shown()) {
        filter.type_min(&typed);
    }
    slider(ui, filter);
    if let Some(typed) = field(ui, max, filter.max_shown()) {
        filter.type_max(&typed);
    }
}

pub fn show(ctx: &Context, state: &mut FilterWindow, filter: &mut LengthFilter) {
    let mut open = state.open;
    let window = egui::Window::new("Filter").open(&mut open).resizable(false).collapsible(false);
    window.min_width(WIDTH).show(ctx, |ui| {
        ui.heading("Game length");
        ui.horizontal(|ui| row(ui, state, filter));
    });
    state.open = open;
}
