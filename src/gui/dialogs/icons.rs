use std::sync::Arc;

use eframe::egui::{ColorImage, Context, IconData, TextureFilter, TextureHandle, TextureOptions};

const PROGRAM: &[u8] = include_bytes!("../../../assets/aoe2-rec-parser.ico");
const EXTERNAL: &[u8] = include_bytes!("../../../assets/external.ico");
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

pub fn external(ctx: &Context) -> TextureHandle {
    let icon = decoded(EXTERNAL);
    let mut rgba = icon.rgba;
    rgba.resize(rgba.len() * EXTERNAL_SHRUNK, 0);
    let size = [icon.width as usize, icon.height as usize * EXTERNAL_SHRUNK];
    let options = TextureOptions { mipmap_mode: Some(TextureFilter::Linear), ..TextureOptions::LINEAR };
    ctx.load_texture("external", ColorImage::from_rgba_unmultiplied(size, &rgba), options)
}
