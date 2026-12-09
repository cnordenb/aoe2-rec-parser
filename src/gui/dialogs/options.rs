use aoe2_rec_parser::{AutoRetry, FetchCount, FetchKind, Mode, SaveIn};
use eframe::egui::{self, Context};
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub mode: Mode,
    pub fetch_count: FetchCount,
    pub fetch_kind: FetchKind,
    pub save_in: SaveIn,
    pub auto_retry: AutoRetry,
}

fn save_in(ui: &mut egui::Ui, save_in: &mut SaveIn) {
    ui.label("Save fetched recordings in:");
    ui.radio_value(save_in, SaveIn::Local, "Local");
    ui.radio_value(save_in, SaveIn::Downloads, "Downloads");
    custom(ui, save_in);
}

fn custom(ui: &mut egui::Ui, save_in: &mut SaveIn) {
    let chosen = if let SaveIn::Custom(folder) = save_in { Some(folder.display().to_string()) } else { None };
    if ui.radio(chosen.is_some(), "Custom").clicked() {
        *save_in = rfd::FileDialog::new().pick_folder().map_or_else(|| save_in.clone(), SaveIn::Custom);
    }
    chosen.into_iter().for_each(|folder| drop(ui.label(folder)));
}

pub fn show(ctx: &Context, open: &mut bool, options: &mut Options) {
    egui::Window::new("Options").open(open).resizable(false).collapsible(false).show(ctx, |ui| {
        ui.label("New recordings:");
        ui.radio_value(&mut options.mode, Mode::Replace, "Replace the recordings held");
        ui.radio_value(&mut options.mode, Mode::Add, "Add to the recordings held");
        ui.separator();
        save_in(ui, &mut options.save_in);
        ui.separator();
        let label = "Automatically wait and retry fetch for remaining recordings after HTTP 429";
        ui.checkbox(&mut options.auto_retry.0, label);
    });
}
