#[path = "driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::PathBuf;

use aoe2_rec_parser::Column;
use aoe2_rec_parser::gui::dialogs::options::Options;
use driver::Driver;
use eframe::egui::{Pos2, Vec2};
use synthetic::{Game, recording, sync};

const TO_BORDER: f32 = 13.0;

fn holding() -> Driver {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("dragged");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("game.aoe2record");
    fs::write(&path, recording(&Game::default(), &[sync(1000)])).unwrap();
    let mut driver = Driver::new();
    driver.drop_files(&[path]);
    assert!(driver.until_shown("1 match"), "the dropped recording was not held");
    driver
}

fn border_before(driver: &Driver, heading: &str) -> Pos2 {
    let place = driver.place_of(heading);
    Pos2::new(place.left() - TO_BORDER, place.center().y)
}

fn saved(options: &Options) -> Options {
    serde_json::from_str(&serde_json::to_string(options).unwrap()).unwrap()
}

#[test]
fn test_329_dragging_a_heading_moves_its_column_to_where_it_is_dropped() {
    let mut driver = Driver::new();
    driver.drag(driver.place_of("Map").center(), driver.place_of("Length").center());
    assert!(driver.place_of("Map").left() > driver.place_of("Length").left());
}

#[test]
fn test_330_dragging_the_right_border_of_a_column_changes_its_width() {
    let mut driver = Driver::new();
    let before = driver.place_of("Length").left();
    let border = border_before(&driver, "Length");
    driver.drag(border, border + Vec2::new(60.0, 0.0));
    assert!(driver.place_of("Length").left() - before > 40.0);
}

#[test]
fn test_331_the_order_of_the_columns_is_kept_between_runs() {
    let mut options = Options::default();
    options.arrangement.move_to(Column::Map, Column::DatePlayed);
    assert_eq!(saved(&options).arrangement.arranged(Column::ALL.to_vec())[0], Column::Map);
}

#[test]
fn test_332_the_widths_of_the_columns_are_kept_between_runs() {
    let mut options = Options::default();
    options.arrangement.widen(Column::Map, 200.0);
    assert_eq!(saved(&options).arrangement.width(Column::Map), Some(200.0));
}

#[test]
fn test_333_the_content_of_a_cell_stands_at_the_left_of_its_cell() {
    let mut driver = holding();
    let border = border_before(&driver, "Length");
    driver.drag(border, border + Vec2::new(100.0, 0.0));
    assert!(driver.place_of("Arabia").left() - driver.place_of("Map").left() < 30.0);
}
