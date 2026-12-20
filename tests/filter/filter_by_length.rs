#[path = "../gui/driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::path::PathBuf;

use aoe2_rec_parser::{Collection, Held, LengthFilter, Mode, parse};
use driver::Driver;
use eframe::egui::{Key, Modifiers, Pos2, Rect};
use synthetic::{Game, recording, sync};

const HUNDRED_HOURS: u64 = 360_000;

fn held(millis: u32) -> Held {
    let recording = parse(&recording(&Game::default(), &[sync(millis)])).unwrap();
    Held { file: millis.to_string(), path: PathBuf::new(), recording, ticked: false, quoted: Vec::new() }
}

fn list() -> Collection {
    let mut list = Collection::default();
    list.accept(vec![Ok(held(60_000)), Ok(held(600_000)), Ok(held(6_000_000))], Mode::Replace);
    list
}

fn between(min: u64, max: u64) -> Collection {
    let mut list = list();
    list.length.set_min(min);
    list.length.set_max(max);
    list
}

fn filter_window() -> Driver {
    let mut driver = Driver::new();
    driver.click("Filter");
    driver
}

fn fields(driver: &Driver) -> Vec<(String, Rect)> {
    let timed = |text: &str| text.len() >= 8 && text.bytes().all(|byte| byte.is_ascii_digit() || byte == b':');
    let mut found: Vec<(String, Rect)> = driver.texts().into_iter().filter(|(text, _)| timed(text)).collect();
    found.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
    found
}

fn dragged(from: f32, to: f32) -> Vec<String> {
    let mut driver = filter_window();
    let found = fields(&driver);
    let (left, right) = (found[0].1.right(), found[1].1.left());
    let at = |part: f32| Pos2::new(left + (right - left) * part, found[0].1.center().y);
    driver.drag(at(from), at(to));
    fields(&driver).into_iter().map(|(text, _)| text).collect()
}

fn typed(field: usize, text: &str) -> Vec<String> {
    let mut driver = filter_window();
    driver.click_at(fields(&driver)[field].1.center());
    driver.press(Key::A, Modifiers::COMMAND);
    driver.type_text(text);
    fields(&driver).into_iter().map(|(text, _)| text).collect()
}

#[test]
fn test_226_the_button_filter_opens_a_window_titled_filter() {
    assert_eq!(filter_window().texts().iter().filter(|(text, _)| text == "Filter").count(), 2);
}

#[test]
fn test_227_the_left_knob_sets_the_minimum_game_length() {
    assert_ne!(dragged(0.25, 0.3)[0], "00:00:00");
}

#[test]
fn test_228_the_right_knob_sets_the_maximum_game_length() {
    assert_ne!(dragged(0.75, 0.7)[1], "100:00:00");
}

#[test]
fn test_229_the_left_end_of_the_slider_is_no_game_length() {
    assert_eq!(LengthFilter::seconds_at(0.0), 0);
}

#[test]
fn test_230_a_game_length_typed_left_of_the_slider_becomes_the_minimum() {
    assert_eq!(typed(0, "00:10:00")[0], "00:10:00");
}

#[test]
fn test_231_the_minimum_game_length_is_none_at_the_start() {
    assert_eq!(Collection::default().length.min_shown(), "00:00:00");
}

#[test]
fn test_232_the_maximum_game_length_is_100_hours_at_the_start() {
    assert_eq!(Collection::default().length.max_shown(), "100:00:00");
}

#[test]
fn test_233_a_recording_shorter_than_the_minimum_is_not_shown() {
    assert_eq!(between(600, HUNDRED_HOURS).shown(), [1, 2]);
}
