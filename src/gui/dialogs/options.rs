use aoe2_rec_parser::{FetchCount, Mode};
use eframe::egui::{self, Context};
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub mode: Mode,
    pub fetch_count: FetchCount,
}

pub fn show(ctx: &Context, open: &mut bool, options: &mut Options) {
    egui::Window::new("Options").open(open).resizable(false).collapsible(false).show(ctx, |ui| {
        ui.label("New recordings:");
        ui.radio_value(&mut options.mode, Mode::Replace, "Replace the recordings held");
        ui.radio_value(&mut options.mode, Mode::Add, "Add to the recordings held");
    });
}
