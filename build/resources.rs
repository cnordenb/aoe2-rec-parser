use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use image::imageops::FilterType;

const SIDE: u32 = 64;

fn key(stem: &str, prefixed: bool) -> String {
    let named = if prefixed { stem.split_once('_').map_or(stem, |(_, rest)| rest) } else { stem };
    named.chars().filter(char::is_ascii_alphanumeric).map(|letter| letter.to_ascii_lowercase()).collect()
}

fn pictures(folder: &str) -> Vec<PathBuf> {
    println!("cargo::rerun-if-changed=assets/{folder}");
    let entries = fs::read_dir(Path::new("assets").join(folder)).expect("the folder of pictures is missing");
    let mut paths: Vec<PathBuf> = entries.map(|entry| entry.expect("a picture could not be listed").path()).collect();
    paths.retain(|path| path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("png")));
    paths.sort();
    paths
}

fn shrunk(picture: &Path, into: &Path) -> PathBuf {
    let small = image::open(picture).expect("a picture could not be read").resize(SIDE, SIDE, FilterType::Lanczos3);
    let path = into.join(picture.file_name().expect("a picture has no name")).with_extension("png");
    small.save(&path).expect("a picture could not be written");
    path
}

fn table(name: &str, folder: &str, prefixed: bool, out: &Path) -> String {
    let into = out.join(folder);
    fs::create_dir_all(&into).expect("the folder of small pictures could not be made");
    let mut text = format!("pub const {name}: &[(&str, &str, &[u8])] = &[\n");
    for picture in pictures(folder) {
        let stem = picture.file_stem().expect("a picture has no name").to_string_lossy().to_string();
        let small = shrunk(&picture, &into);
        let file = format!("{stem}.png");
        writeln!(text, "    ({:?}, {file:?}, include_bytes!({:?})),", key(&stem, prefixed), small.display().to_string())
            .expect("the table of pictures could not be written");
    }
    text + "];\n"
}

fn main() {
    println!("cargo::rerun-if-changed=assets/icons/aoe2-rec-parser.ico");
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("Cargo names no folder for what is built"));
    let tables = table("MAPS", "maps", true, &out) + &table("CIVILIZATIONS", "civs", false, &out);
    fs::write(out.join("pictures.rs"), tables).expect("the tables of pictures could not be written");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/icons/aoe2-rec-parser.ico");
        resource.compile().expect("the icon could not be put into the program file");
    }
}
