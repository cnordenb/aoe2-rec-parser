#[path = "../gui/driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::PathBuf;

use driver::Driver;
use synthetic::{Game, recording, sync};

fn menu(dir: &str) -> Driver {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("raw_menu").join(dir);
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("a.aoe2record");
    fs::write(&path, recording(&Game::default(), &[sync(1000)])).unwrap();
    let mut driver = Driver::new();
    driver.drop_files(&[path]);
    assert!(driver.until_shown("Arabia"));
    driver.right_click("Arabia");
    driver
}

#[test]
fn test_440_the_menu_of_a_recording_has_the_item_export_raw_text() {
    assert!(menu("item").shows("Export raw text"));
}

#[test]
fn test_441_export_raw_text_stands_last_in_the_menu_of_a_recording() {
    let driver = menu("last");
    let item = driver.place_of("Export raw text");
    let column = |place: &eframe::egui::Rect| place.left() == item.left() && place.top() > item.top();
    let texts = driver.texts().into_iter();
    let below: Vec<String> = texts.filter(|(_, place)| column(place)).map(|(text, _)| text).collect();
    assert_eq!(below, Vec::<String>::new());
}

#[test]
fn test_442_the_file_menu_has_no_item_export_raw_text() {
    let mut driver = Driver::new();
    driver.click("File");
    assert!(!driver.shows("Export raw text"));
}
