use std::path::PathBuf;
use std::process::Command;

use aoe2_rec_parser::{Held, Report, Selected, SteamId, Violation, make_report};
use eframe::egui::{self, Context};

use crate::loader::reports;

const SUPPORT: &str = "https://support.ageofempires.com/hc/en-us/requests/new?ticket_form_id=360001706471";

pub struct ReportWindow {
    pub open: bool,
    choice: Violation,
}

impl Default for ReportWindow {
    fn default() -> Self {
        Self { open: false, choice: Violation::EloDeflation }
    }
}

pub fn show(ctx: &Context, window: &mut ReportWindow, ready: bool) -> Option<Violation> {
    let choice = &mut window.choice;
    let frame = egui::Window::new("Report player").open(&mut window.open).resizable(false).collapsible(false);
    let shown = frame.show(ctx, |ui| {
        Violation::ALL.iter().for_each(|&violation| {
            ui.radio_value(choice, violation, violation.name());
        });
        ui.add_enabled(ready, egui::Button::new("Make report")).clicked().then_some(*choice)
    });
    let made = shown.and_then(|shown| shown.inner.flatten());
    window.open &= made.is_none();
    made
}

fn open_all(folder: PathBuf) {
    Command::new("explorer").arg(folder).spawn().ok();
    Command::new("explorer").arg(SUPPORT).spawn().ok();
}

pub fn make(held: &[Held], player: &Selected, steam: &SteamId, violation: Violation) -> Option<String> {
    let report = make_report(held, player, steam, violation).map_err(|none| none.to_string());
    let written =
        |report: Report| report.write(&reports()).map_err(|error| format!("Could not make the report: {error}"));
    report.and_then(written).map(open_all).err()
}
