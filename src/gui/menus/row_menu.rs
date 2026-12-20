use crate::gui::dialogs::help::marker;
use crate::{Held, Site, reveal};
use eframe::egui::{Button, OpenUrl, TextureHandle, Ui};

fn view(ui: &mut Ui, site: Site, held: &Held, external: &TextureHandle) {
    let page = site.page(held);
    let item = Button::new((site.item(), marker(ui, external)));
    let button = ui.add_enabled(page.is_some(), item).on_hover_text("Open the match's page in the web browser.");
    if let Some(page) = page.filter(|_| button.clicked()) {
        ui.ctx().open_url(OpenUrl::new_tab(page));
    }
}

pub fn show(ui: &mut Ui, held: &Held, external: &TextureHandle) -> bool {
    let folder = ui.button("Open containing folder").on_hover_text("Show the recording's file in its folder.");
    if folder.clicked() {
        reveal(&held.path).spawn().ok();
    }
    Site::ALL.into_iter().for_each(|site| view(ui, site, held, external));
    ui.button("Export raw text").on_hover_text("Save this recording as readable text.").clicked()
}
