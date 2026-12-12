use std::collections::HashMap;
use std::sync::Arc;

use crate::{Cell, Display, Global, Icon};
use eframe::egui::{
    ColorImage, Context, IconData, Image, TextStyle, TextureFilter, TextureHandle, TextureOptions, Ui, Vec2,
};

const PROGRAM: &[u8] = include_bytes!("../../../assets/icons/aoe2-rec-parser.ico");
const EXTERNAL: &[u8] = include_bytes!("../../../assets/icons/external.ico");
pub const EXTERNAL_SHRUNK: usize = 3;

fn png(ico: &[u8]) -> &[u8] {
    let number =
        |at: usize| ico.get(at..at + 4).map_or(0, |bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
    let (size, start) = (number(14) as usize, number(18) as usize);
    ico.get(start..start + size).unwrap_or_default()
}

fn decoded(ico: &[u8]) -> IconData {
    eframe::icon_data::from_png_bytes(png(ico)).unwrap_or_default()
}

pub fn program() -> Arc<IconData> {
    Arc::new(decoded(PROGRAM))
}

fn texture(ctx: &Context, icon: Icon) -> TextureHandle {
    let decoded = eframe::icon_data::from_png_bytes(icon.png()).unwrap_or_default();
    let size = [decoded.width as usize, decoded.height as usize];
    ctx.load_texture(icon.file(), ColorImage::from_rgba_unmultiplied(size, &decoded.rgba), TextureOptions::LINEAR)
}

#[derive(Default)]
pub struct Pictures(HashMap<&'static str, TextureHandle>);

pub struct Look<'a> {
    pub pictures: &'a mut Pictures,
    pub display: Display,
    pub global: Global,
}

impl Look<'_> {
    pub fn image(&mut self, ui: &Ui, icon: Icon) -> Image<'static> {
        let size = Vec2::splat(ui.text_style_height(&TextStyle::Body));
        let textures = &mut self.pictures.0;
        Image::new((textures.entry(icon.file()).or_insert_with(|| texture(ui.ctx(), icon)).id(), size))
    }

    pub fn parts(&mut self, ui: &Ui, cell: Cell) -> (Option<Image<'static>>, String) {
        let cell = self.display.of(cell);
        (cell.icon.map(|icon| self.image(ui, icon)), cell.text)
    }

    pub fn value(&mut self, ui: &mut Ui, cell: Cell) {
        let (image, text) = self.parts(ui, cell);
        ui.horizontal(|ui| {
            image.into_iter().for_each(|image| drop(ui.add(image)));
            ui.label(text);
        });
    }
}

pub fn external(ctx: &Context) -> TextureHandle {
    let icon = decoded(EXTERNAL);
    let mut rgba = icon.rgba;
    rgba.resize(rgba.len() * EXTERNAL_SHRUNK, 0);
    let size = [icon.width as usize, icon.height as usize * EXTERNAL_SHRUNK];
    let options = TextureOptions { mipmap_mode: Some(TextureFilter::Linear), ..TextureOptions::LINEAR };
    ctx.load_texture("external", ColorImage::from_rgba_unmultiplied(size, &rgba), options)
}
