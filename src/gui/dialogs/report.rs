use std::path::PathBuf;
use std::process::Command;

use aoe2_rec_parser::{Report, Violation, Written};
use eframe::egui::{self, Context, Pos2, ScrollArea, TextEdit, Ui, Vec2, ViewportBuilder, ViewportId};

use super::icons;
use super::progress::{self, Asked, Making};

const OPENED: Vec2 = Vec2::new(800.0, 650.0);
const BODY_ROWS: usize = 32;
const SUPPORT: &str = "https://support.ageofempires.com/hc/en-us/requests/new?ticket_form_id=360001706471";
const STEAM_WAIT: &str = "Looking up the Steam ID...";

struct Made {
    subject: String,
    body: String,
    warning: Option<String>,
}

pub struct ReportWindow {
    pub open: bool,
    choice: Violation,
    made: Option<Made>,
    making: Option<Making>,
    opened: Option<(Pos2, Vec2)>,
}

impl Default for ReportWindow {
    fn default() -> Self {
        Self { open: false, choice: Violation::EloDeflation, made: None, making: None, opened: None }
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

fn make_button(ui: &mut Ui, ready: bool, idle: bool) -> bool {
    ui.horizontal(|ui| {
        let clicked = ui.add_enabled(ready & idle, egui::Button::new("Make report")).clicked();
        if !ready {
            ui.spinner();
            ui.label(STEAM_WAIT);
        }
        clicked
    })
    .inner
}

fn contents(ui: &mut Ui, window: &mut ReportWindow, ready: bool) -> Option<Violation> {
    let ReportWindow { choice, made, making, .. } = window;
    Violation::ALL.iter().for_each(|&violation| {
        ui.radio_value(choice, violation, violation.name());
    });
    let clicked = make_button(ui, ready, making.is_none()).then_some(*choice);
    made.iter_mut().for_each(|made| fields(ui, made));
    progress::show(ui.ctx(), making).into_iter().for_each(|(report, written)| finished(made, report, written));
    clicked
}

fn centred(ctx: &Context) -> (Pos2, Vec2) {
    let (main, screen) = ctx.input(|input| (input.viewport().outer_rect, input.viewport().monitor_size));
    let size = screen.map_or(OPENED, |screen| OPENED.min(screen));
    let centre = main.map_or(Pos2::ZERO + size / 2.0, |main| main.center());
    let at = centre - size / 2.0;
    (Pos2::new(at.x, at.y.max(0.0)), size)
}

pub fn show(ctx: &Context, window: &mut ReportWindow, ready: bool) -> Option<Violation> {
    if !window.open {
        (window.made, window.opened) = (None, None);
        return None;
    }
    let (at, size) = *window.opened.get_or_insert_with(|| centred(ctx));
    let builder = ViewportBuilder::default()
        .with_title("Report player")
        .with_icon(icons::program())
        .with_position(at)
        .with_inner_size(size);
    ctx.show_viewport_immediate(ViewportId::from_hash_of("report player"), builder, |ui, _| {
        window.open &= !ui.input(|input| input.viewport().close_requested());
        egui::CentralPanel::default().show(ui, |ui| contents(ui, window, ready)).inner
    })
}

fn open_all(folder: PathBuf) {
    Command::new("explorer").arg(folder).spawn().ok();
    Command::new("rundll32").args(["url.dll,FileProtocolHandler", SUPPORT]).spawn().ok();
}

fn finished(made: &mut Option<Made>, report: Report, written: Written) {
    let warning = written.warning();
    *made = Some(Made { subject: report.subject, body: report.body, warning });
    open_all(written.folder);
}

pub fn make(window: &mut ReportWindow, asked: Asked, ctx: &Context) {
    window.made = None;
    window.making = Some(progress::start(asked, ctx.clone()));
}
