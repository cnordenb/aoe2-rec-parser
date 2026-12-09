use std::path::{Path, PathBuf};

use aoe2_rec_parser::savegame_folder;
use eframe::egui::{self, Context, Ui};

use crate::loader::{downloads, home};

#[derive(Default)]
pub struct OpenFrom {
    pub open: bool,
    missing: bool,
}

fn pick(folder: Option<&Path>) -> Vec<PathBuf> {
    let dialog = rfd::FileDialog::new().add_filter("Recorded game", &["aoe2record"]);
    let dialog = folder.into_iter().fold(dialog, |dialog, folder| dialog.set_directory(folder));
    dialog.pick_files().unwrap_or_default()
}

fn local(state: &mut OpenFrom) -> Vec<PathBuf> {
    let folder = savegame_folder(&home());
    state.missing = folder.is_none();
    folder.map(|folder| pick(Some(&folder))).unwrap_or_default()
}

fn previous_downloads() -> Vec<PathBuf> {
    let folder = downloads();
    std::fs::create_dir_all(&folder).ok();
    pick(Some(&folder))
}

fn explore(ui: &mut Ui) -> bool {
    ui.button("Explore...").on_hover_text("Open recordings from any folder.").clicked()
}

fn choices(ui: &mut Ui, state: &mut OpenFrom) -> Option<Vec<PathBuf>> {
    if ui.button("Local").on_hover_text("Open recordings from the game's savegame folder.").clicked() {
        return Some(local(state));
    }
    if ui.button("Previous downloads").on_hover_text("Open recordings fetched before.").clicked() {
        return Some(previous_downloads());
    }
    explore(ui).then(|| pick(None))
}

fn missing(ctx: &Context, state: &mut OpenFrom) -> Option<Vec<PathBuf>> {
    let window = egui::Window::new("Local").resizable(false).collapsible(false);
    let shown = window.show(ctx, |ui| {
        ui.label("savegame folder cannot be found");
        let explore = ui.horizontal(|ui| {
            let explore = explore(ui);
            let cancel = ui.button("Cancel").on_hover_text("Close this message without opening anything.");
            state.missing &= !cancel.clicked();
            explore
        });
        explore.inner.then(|| pick(None))
    });
    let chosen = shown.and_then(|shown| shown.inner.flatten());
    state.missing &= chosen.is_none();
    chosen
}

pub fn show(ctx: &Context, state: &mut OpenFrom) -> Vec<PathBuf> {
    let mut open = state.open;
    let window = egui::Window::new("Open").open(&mut open).resizable(false).collapsible(false);
    let shown = window.show(ctx, |ui| choices(ui, state));
    let chosen = shown.and_then(|shown| shown.inner.flatten());
    state.open = open && chosen.is_none();
    let from_message = state.missing.then(|| missing(ctx, state)).flatten();
    chosen.or(from_message).unwrap_or_default()
}
