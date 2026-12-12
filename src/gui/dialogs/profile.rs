use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::{
    Ask, AutoRetry, Batch, FetchCount, FetchError, FetchKind, Pacing, Progress, Stage, Tell, Told, cancellable, fetch,
    fetch_streak, getter, retrying,
};
use eframe::egui::{self, Context, Ui};

use crate::gui::loader::{Job, Signals};

#[derive(Default)]
pub struct Profile {
    pub open: bool,
    text: String,
}

#[derive(Clone, Copy)]
pub enum Wanted {
    Latest(u32, (FetchCount, FetchKind)),
    Streak(u32),
}

impl Wanted {
    fn stage(self) -> Stage {
        if let Self::Latest(..) = self { Stage::Listing } else { Stage::ReadingStreak }
    }

    fn attempt(self, folder: &Path, ask: Ask, tell: Tell) -> Result<Batch, FetchError> {
        if let Self::Latest(id, wanted) = self {
            fetch(id, wanted, folder, ask, tell)
        } else {
            fetch_streak(self.id(), folder, ask, tell)
        }
    }

    fn id(self) -> u32 {
        let (Self::Latest(id, _) | Self::Streak(id)) = self;
        id
    }

    fn run(self, folder: &Path, ask: Ask, tell: Tell) -> Batch {
        self.attempt(folder, ask, tell).unwrap_or_else(|error| Batch::failed(self.id(), &error))
    }

    fn chosen(id: u32, wanted: (FetchCount, FetchKind), latest: bool, streak: bool) -> Option<Self> {
        if latest { Some(Self::Latest(id, wanted)) } else { streak.then_some(Self::Streak(id)) }
    }
}

fn number_to_fetch(ui: &mut Ui, count: &mut FetchCount) {
    ui.horizontal(|ui| {
        let label = ui.label("Matches to fetch:");
        let mut typed = i64::from(count.get());
        ui.add(egui::DragValue::new(&mut typed)).labelled_by(label.id);
        *count = FetchCount::new(typed);
        *count = if ui.button("-").on_hover_text("Fetch one match fewer.").clicked() { count.lower() } else { *count };
        *count = if ui.button("+").on_hover_text("Fetch one match more.").clicked() { count.raise() } else { *count };
        let mut slid = count.get();
        ui.add(egui::Slider::new(&mut slid, FetchCount::LEAST..=FetchCount::MOST).show_value(false));
        *count = FetchCount::new(i64::from(slid));
    });
}

fn button(ui: &mut Ui, enabled: bool, label: &str, tooltip: &str) -> bool {
    ui.add_enabled(enabled, egui::Button::new(label)).on_hover_text(tooltip).clicked()
}

fn buttons(ui: &mut Ui, enabled: bool, kind: &mut FetchKind) -> (bool, bool) {
    let shown = ui.horizontal(|ui| {
        let latest = button(ui, enabled, "Fetch", "Fetch the recordings of the latest matches of this profile ID.");
        let tooltip = "Fetch the recordings of this profile ID's current win streak.";
        let streak = button(ui, enabled, "Current win streak", tooltip);
        ui.radio_value(kind, FetchKind::Any, "Any");
        ui.radio_value(kind, FetchKind::Ranked1v1, "Ranked 1v1");
        (latest, streak)
    });
    shown.inner
}

fn form(ui: &mut Ui, text: &mut String, wanted: Choices, idle: bool) -> Option<Wanted> {
    ui.horizontal(|ui| {
        let label = ui.label("Profile ID:");
        ui.text_edit_singleline(text).labelled_by(label.id);
    });
    let (count, kind) = wanted;
    number_to_fetch(ui, count);
    let id = text.trim().parse::<u32>().ok();
    let (latest, streak) = buttons(ui, idle && id.is_some(), kind);
    Wanted::chosen(id?, (*count, *kind), latest, streak)
}

type Choices<'a> = (&'a mut FetchCount, &'a mut FetchKind);

pub fn show(ctx: &Context, profile: &mut Profile, wanted: Choices, idle: bool) -> Option<Wanted> {
    let window = egui::Window::new("Fetch by profile ID").open(&mut profile.open).resizable(false).collapsible(false);
    let shown = window.show(ctx, |ui| form(ui, &mut profile.text, wanted, idle));
    let chosen = shown.and_then(|shown| shown.inner.flatten());
    profile.open &= chosen.is_none();
    chosen
}

fn second_waited(left: u64, cancel: &AtomicBool, report: &mut dyn FnMut(Told)) -> bool {
    report(Told::Progress(Progress { stage: Stage::Retrying(left), done: 0, total: 0 }));
    std::thread::sleep(Duration::from_secs(1));
    !cancel.load(Ordering::Relaxed)
}

fn waited(seconds: u64, cancel: &AtomicBool, report: &mut dyn FnMut(Told)) -> bool {
    !cancel.load(Ordering::Relaxed) && (1..=seconds).rev().all(|left| second_waited(left, cancel, report))
}

fn tenth_waited(cancel: &AtomicBool) -> bool {
    std::thread::sleep(Duration::from_millis(100));
    !cancel.load(Ordering::Relaxed)
}

fn paused(seconds: u64, cancel: &AtomicBool) -> bool {
    (0..seconds * 10).all(|_| tenth_waited(cancel))
}

fn paced(told: Told, pacing: &Pacing, signals: &Signals, report: &mut dyn FnMut(Told)) {
    if let Told::Before(index) = told {
        paused(pacing.delay(index, signals.delay.load(Ordering::Relaxed)), &signals.cancel);
    } else {
        report(told);
    }
}

pub fn fetching(wanted: Wanted, folder: PathBuf, auto: AutoRetry) -> (Job, Progress) {
    let job: Job = Box::new(move |report, signals| {
        let (report, pacing) = (RefCell::new(report), Pacing::default());
        let wait = |seconds| waited(seconds, &signals.cancel, &mut |told| (report.borrow_mut())(told));
        let mut ask = cancellable(retrying(auto, getter(), pacing.noting(wait)), &signals.cancel);
        let mut tell = |told| paced(told, &pacing, signals, &mut |told| (report.borrow_mut())(told));
        Ok(wanted.run(&folder, &mut ask, &mut tell))
    });
    (job, Progress { stage: wanted.stage(), done: 0, total: 0 })
}
