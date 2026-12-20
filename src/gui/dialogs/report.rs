use std::path::PathBuf;
use std::process::Command;

use crate::gui::reporting::chat_list::{self, Quoted};
use crate::{Held, Report, Selected, Violation, Written};
use eframe::egui::{
    self, Align, Context, Layout, Pos2, ScrollArea, TextEdit, TextureHandle, Ui, Vec2, ViewportBuilder, ViewportId,
};

use super::help::marker;
use super::icons;
use super::progress::{self, Asked, Making};

const OPENED: Vec2 = Vec2::new(800.0, 650.0);
const BODY_ROWS: usize = 32;
const SUPPORT: &str = "https://support.ageofempires.com/hc/en-us/requests/new?ticket_form_id=360001706471";
const STEAM_WAIT: &str = "Looking up the Steam ID...";
const CONTACT: &str = "Contact Support";
const SKIP: &str = "Skip compression when possible";
const SKIP_TOOLTIP: &str = "Skip compressing matches to zip file if they are 5 or fewer";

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
    external: Option<TextureHandle>,
    pub quoted: Quoted,
}

impl Default for ReportWindow {
    fn default() -> Self {
        let choice = Violation::EloDeflation;
        Self { open: false, choice, made: None, making: None, opened: None, external: None, quoted: Quoted::default() }
    }
}

fn copyable(ui: &mut Ui, label: &str, text: &str) {
    ui.horizontal(|ui| {
        ui.label(label);
        let tooltip = format!("Copy the {} to the clipboard.", label.to_lowercase());
        if ui.button("Copy").on_hover_text(tooltip).clicked() {
            ui.ctx().copy_text(text.to_owned());
        }
    });
}

fn contact(ui: &mut Ui, external: &TextureHandle) {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add(marker(ui, external));
        ui.hyperlink_to(CONTACT, SUPPORT);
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

fn make_button(ui: &mut Ui, ready: bool, idle: bool, link: Option<&TextureHandle>) -> bool {
    ui.horizontal(|ui| {
        let button = ui.add_enabled(ready & idle, egui::Button::new("Make report"));
        let clicked = button.on_hover_text("Make the report and open the support form.").clicked();
        if !ready {
            ui.spinner();
            ui.label(STEAM_WAIT);
        }
        link.into_iter().for_each(|external| contact(ui, external));
        clicked
    })
    .inner
}

pub struct About<'a> {
    pub held: &'a [Held],
    pub player: &'a Selected,
    pub ready: bool,
}

fn contents(ui: &mut Ui, window: &mut ReportWindow, about: &About, skip: &mut bool) -> Option<Violation> {
    let ReportWindow { choice, made, making, external, quoted, .. } = window;
    let ready = about.ready;
    let mut radio = |ui: &mut Ui, violation: Violation| {
        ui.radio_value(choice, violation, violation.name()).on_hover_text(violation.tooltip());
    };
    ui.horizontal(|ui| {
        radio(ui, Violation::ALL[0]);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.checkbox(skip, SKIP).on_hover_text(SKIP_TOOLTIP));
    });
    Violation::ALL[1..].iter().for_each(|&violation| radio(ui, violation));
    if *choice == Violation::ChatMessages {
        chat_list::show(ui, about.held, about.player, quoted);
    }
    let external = &*external.get_or_insert_with(|| icons::external(ui.ctx()));
    let clicked = make_button(ui, ready, making.is_none(), made.as_ref().map(|_| external)).then_some(*choice);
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

pub fn show(ctx: &Context, window: &mut ReportWindow, about: &About, skip: &mut bool) -> Option<Violation> {
    if !window.open {
        (window.made, window.opened) = (None, None);
        window.quoted.clear();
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
        egui::CentralPanel::default().show(ui, |ui| contents(ui, window, about, skip)).inner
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
