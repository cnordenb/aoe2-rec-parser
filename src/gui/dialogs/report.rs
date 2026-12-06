use std::path::PathBuf;
use std::process::Command;

use aoe2_rec_parser::{Held, Report, Selected, SteamId, Streak, Violation, make_report};
use eframe::egui::{self, Align2, Context, ScrollArea, TextEdit, Ui, Vec2};

use crate::loader::reports;

const OPENED: Vec2 = Vec2::new(1320.0, 1040.0);
const BODY_ROWS: usize = 32;
const SUPPORT: &str = "https://support.ageofempires.com/hc/en-us/requests/new?ticket_form_id=360001706471";

struct Made {
    subject: String,
    body: String,
    warning: Option<String>,
}

pub struct ReportWindow {
    pub open: bool,
    choice: Violation,
    made: Option<Made>,
}

impl Default for ReportWindow {
    fn default() -> Self {
        Self { open: false, choice: Violation::EloDeflation, made: None }
    }
}

fn copyable(ui: &mut Ui, label: &str, text: &str) {
    ui.horizontal(|ui| {
        ui.label(label);
        if ui.button("Copy").clicked() {
            ui.ctx().copy_text(text.to_owned());
        }
    });
}

fn fields(ui: &mut Ui, made: &mut Made) {
    if let Some(warning) = &made.warning {
        ui.colored_label(ui.visuals().warn_fg_color, warning);
    }
    copyable(ui, "Subject", &made.subject);
    ui.add(TextEdit::singleline(&mut made.subject).desired_width(f32::INFINITY));
    copyable(ui, "Body", &made.body);
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.add(TextEdit::multiline(&mut made.body).desired_width(f32::INFINITY).desired_rows(BODY_ROWS));
    });
}

pub fn show(ctx: &Context, window: &mut ReportWindow, ready: bool) -> Option<Violation> {
    let ReportWindow { open, choice, made } = window;
    let area = ctx.content_rect();
    let frame = egui::Window::new("Report player").open(open).resizable(true).collapsible(false);
    let frame = frame.pivot(Align2::CENTER_CENTER).default_pos(area.center()).default_size(OPENED.min(area.size()));
    let shown = frame.show(ctx, |ui| {
        Violation::ALL.iter().for_each(|&violation| {
            ui.radio_value(choice, violation, violation.name());
        });
        let clicked = ui.add_enabled(ready, egui::Button::new("Make report")).clicked().then_some(*choice);
        made.iter_mut().for_each(|made| fields(ui, made));
        clicked
    });
    window.made = window.made.take().filter(|_| window.open);
    shown.and_then(|shown| shown.inner.flatten())
}

fn open_all(folder: PathBuf) {
    Command::new("explorer").arg(folder).spawn().ok();
    Command::new("rundll32").args(["url.dll,FileProtocolHandler", SUPPORT]).spawn().ok();
}

pub fn make(
    window: &mut ReportWindow,
    (held, player, steam): (&[Held], &Selected, &SteamId),
    violation: Violation,
    streak: Option<&Streak>,
) -> Option<String> {
    window.made = None;
    let report = make_report(held, player, steam, violation, streak).map_err(|none| none.to_string());
    let written = |report: Report| {
        let written = report.write(&reports()).map_err(|error| format!("Could not make the report: {error}"))?;
        let (warning, folder) = (written.warning(), written.folder);
        window.made = Some(Made { subject: report.subject, body: report.body, warning });
        Ok(folder)
    };
    report.and_then(written).map(open_all).err()
}
