use std::path::PathBuf;

use aoe2_rec_parser::{MAX_HELD, Progress, Stage, fetch, getter};
use eframe::egui::{self, Context, Ui};

use crate::loader::Job;

#[derive(Default)]
pub struct Profile {
    pub open: bool,
    text: String,
}

fn form(ui: &mut Ui, text: &mut String, idle: bool) -> Option<u32> {
    ui.horizontal(|ui| {
        let label = ui.label("Profile ID:");
        ui.text_edit_singleline(text).labelled_by(label.id);
    });
    let id = text.trim().parse::<u32>().ok();
    let clicked = ui.add_enabled(idle && id.is_some(), egui::Button::new("Fetch")).clicked();
    id.filter(|_| clicked)
}

pub fn show(ctx: &Context, profile: &mut Profile, idle: bool) -> Option<u32> {
    let window = egui::Window::new("Fetch by profile ID").open(&mut profile.open).resizable(false).collapsible(false);
    let chosen = window.show(ctx, |ui| form(ui, &mut profile.text, idle)).and_then(|shown| shown.inner.flatten());
    profile.open &= chosen.is_none();
    chosen
}

fn downloads() -> PathBuf {
    std::env::current_exe().unwrap_or_default().with_file_name("downloads")
}

pub fn fetching(id: u32) -> (Job, Progress) {
    let job: Job = Box::new(move |report| {
        let mut get = getter();
        fetch(id, &downloads(), &mut get, report).map_err(|error| error.to_string())
    });
    (job, Progress { stage: Stage::Fetching, done: 0, total: MAX_HELD })
}
