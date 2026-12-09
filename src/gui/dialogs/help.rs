use aoe2_rec_parser::{DONATE, Linked, SOURCE, SUPPORT, THANKS, USAGE_RULES, about};
use eframe::egui::{self, Context, Image, OpenUrl, TextStyle, TextureHandle, Ui, Vec2};

use super::icons::EXTERNAL_SHRUNK;

const WIDTH: f32 = 420.0;

#[derive(Default)]
pub struct Help {
    pub support: bool,
    pub about: bool,
}

pub fn marker(ui: &Ui, external: &TextureHandle) -> Image<'static> {
    let height = ui.text_style_height(&TextStyle::Body);
    Image::new((external.id(), Vec2::new(height / EXTERNAL_SHRUNK as f32, height)))
}

pub fn menu(ui: &mut Ui, help: &mut Help, external: &TextureHandle) {
    help.support |= ui.button("Support").on_hover_text("Show where to send questions and feedback.").clicked();
    let donate = ui.button(("Donate", marker(ui, external)));
    if donate.on_hover_text("Open the donation page in your web browser.").clicked() {
        ui.ctx().open_url(OpenUrl::new_tab(DONATE));
    }
    help.about |= ui.button("About").on_hover_text("Show the version, the licences and the thanks.").clicked();
}

fn words(ui: &mut Ui, text: &str) {
    if !text.is_empty() {
        ui.label(text);
    }
}

fn linked(ui: &mut Ui, line: &[Linked], external: &TextureHandle) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for part in line {
            words(ui, part.before);
            ui.hyperlink_to(part.link, part.url);
            ui.add(marker(ui, external));
            words(ui, part.after);
        }
    });
}

fn window(ctx: &Context, title: &str, open: &mut bool, contents: impl FnOnce(&mut Ui)) {
    let window = egui::Window::new(title).open(open).resizable(false).collapsible(false).default_width(WIDTH);
    window.show(ctx, contents);
}

pub fn show(ctx: &Context, help: &mut Help, external: &TextureHandle) {
    window(ctx, "Support", &mut help.support, |ui| linked(ui, &[SUPPORT], external));
    window(ctx, "About", &mut help.about, |ui| {
        let [named, created, ..] = about();
        ui.label(named);
        ui.label(created);
        linked(ui, &[USAGE_RULES], external);
        linked(ui, &[SOURCE], external);
        linked(ui, &THANKS, external);
    });
}
