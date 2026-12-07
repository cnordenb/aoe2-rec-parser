use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use aoe2_rec_parser::{
    Ask, AutoRetry, Batch, FetchCount, FetchError, Progress, Stage, fetch, fetch_streak, getter, retrying,
};
use eframe::egui::{self, Context, Ui};

use crate::loader::Job;

#[derive(Default)]
pub struct Profile {
    pub open: bool,
    text: String,
}

#[derive(Clone, Copy)]
pub enum Wanted {
    Latest(u32, FetchCount),
    Streak(u32),
}

impl Wanted {
    fn stage(self) -> Stage {
        if let Self::Latest(..) = self { Stage::Listing } else { Stage::ReadingStreak }
    }

    fn attempt(self, folder: &Path, ask: Ask, report: &mut dyn FnMut(Progress)) -> Result<Batch, FetchError> {
        match self {
            Self::Latest(id, count) => fetch(id, count, folder, ask, report),
            Self::Streak(id) => fetch_streak(id, folder, ask, report),
        }
    }

    fn id(self) -> u32 {
        let (Self::Latest(id, _) | Self::Streak(id)) = self;
        id
    }

    fn run(self, folder: &Path, ask: Ask, report: &mut dyn FnMut(Progress)) -> Batch {
        self.attempt(folder, ask, report).unwrap_or_else(|error| Batch::failed(self.id(), &error))
    }

    fn chosen(id: u32, count: FetchCount, latest: bool, streak: bool) -> Option<Self> {
        if latest { Some(Self::Latest(id, count)) } else { streak.then_some(Self::Streak(id)) }
    }
}

fn number_to_fetch(ui: &mut Ui, count: &mut FetchCount) {
    ui.horizontal(|ui| {
        let label = ui.label("Matches to fetch:");
        let mut typed = i64::from(count.get());
        ui.add(egui::DragValue::new(&mut typed)).labelled_by(label.id);
        *count = FetchCount::new(typed);
        *count = if ui.button("-").clicked() { count.lower() } else { *count };
        *count = if ui.button("+").clicked() { count.raise() } else { *count };
        let mut slid = count.get();
        ui.add(egui::Slider::new(&mut slid, FetchCount::LEAST..=FetchCount::MOST).show_value(false));
        *count = FetchCount::new(i64::from(slid));
    });
}

fn buttons(ui: &mut Ui, enabled: bool) -> (bool, bool) {
    let shown = ui.horizontal(|ui| {
        let latest = ui.add_enabled(enabled, egui::Button::new("Fetch")).clicked();
        (latest, ui.add_enabled(enabled, egui::Button::new("Current win streak")).clicked())
    });
    shown.inner
}

fn form(ui: &mut Ui, text: &mut String, count: &mut FetchCount, idle: bool) -> Option<Wanted> {
    ui.horizontal(|ui| {
        let label = ui.label("Profile ID:");
        ui.text_edit_singleline(text).labelled_by(label.id);
    });
    number_to_fetch(ui, count);
    let id = text.trim().parse::<u32>().ok();
    let (latest, streak) = buttons(ui, idle && id.is_some());
    Wanted::chosen(id?, *count, latest, streak)
}

pub fn show(ctx: &Context, profile: &mut Profile, count: &mut FetchCount, idle: bool) -> Option<Wanted> {
    let window = egui::Window::new("Fetch by profile ID").open(&mut profile.open).resizable(false).collapsible(false);
    let shown = window.show(ctx, |ui| form(ui, &mut profile.text, count, idle));
    let chosen = shown.and_then(|shown| shown.inner.flatten());
    profile.open &= chosen.is_none();
    chosen
}

fn second_waited(left: u64, cancel: &AtomicBool, report: &mut dyn FnMut(Progress)) -> bool {
    report(Progress { stage: Stage::Retrying(left), done: 0, total: 0 });
    std::thread::sleep(Duration::from_secs(1));
    !cancel.load(Ordering::Relaxed)
}

fn waited(seconds: u64, cancel: &AtomicBool, report: &mut dyn FnMut(Progress)) -> bool {
    !cancel.load(Ordering::Relaxed) && (1..=seconds).rev().all(|left| second_waited(left, cancel, report))
}

pub fn fetching(wanted: Wanted, folder: PathBuf, auto: AutoRetry) -> (Job, Progress) {
    let job: Job = Box::new(move |report, cancel| {
        let report = RefCell::new(report);
        let wait = |seconds| waited(seconds, cancel, &mut |progress| (report.borrow_mut())(progress));
        let mut ask = retrying(auto, getter(), wait);
        Ok(wanted.run(&folder, &mut ask, &mut |progress| (report.borrow_mut())(progress)))
    });
    (job, Progress { stage: wanted.stage(), done: 0, total: 0 })
}
