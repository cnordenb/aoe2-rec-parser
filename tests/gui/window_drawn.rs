#[path = "driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::PathBuf;

use aoe2_rec_parser::gui::dialogs::options::Options;
use driver::Driver;
use eframe::egui::{Key, Modifiers, Pos2};
use synthetic::{Game, recording, sync};

fn folder(dir: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("window").join(dir);
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn written(dir: &str, millis: &[u32]) -> Vec<PathBuf> {
    let folder = folder(dir);
    let write = |millis: &u32| {
        let path = folder.join(format!("game_{millis}.aoe2record"));
        fs::write(&path, recording(&Game::default(), &[sync(*millis)])).unwrap();
        path
    };
    millis.iter().map(write).collect()
}

fn holding(dir: &str, millis: &[u32]) -> Driver {
    let mut driver = Driver::new();
    driver.drop_files(&written(dir, millis));
    assert!(driver.until_shown(&format!("{} matches", millis.len())), "the dropped recordings were not held");
    driver
}

fn first_of(driver: &Driver, a: &str, b: &str) -> String {
    let above = driver.place_of(a).top() < driver.place_of(b).top();
    String::from(if above { a } else { b })
}

fn broken(dir: &str) -> Driver {
    let mut driver = Driver::new();
    let path = folder(dir).join("broken.aoe2record");
    fs::write(&path, b"not a recording").unwrap();
    driver.drop_files(&[path]);
    assert!(driver.until_shown("Dismiss errors"));
    driver.frames(2);
    driver
}

#[test]
fn test_233_clear_in_the_file_menu_removes_every_recording() {
    let mut driver = holding("clear", &[1000, 3000]);
    driver.click("File");
    driver.click("Clear");
    assert!(driver.shows("0 matches"));
}

#[test]
fn test_234_open_in_the_file_menu_shows_the_choice_of_where_to_open_from() {
    let mut driver = Driver::new();
    driver.click("File");
    driver.click("Open");
    assert!(driver.shows("Previous downloads"));
}

#[test]
fn test_235_fetch_by_profile_id_shows_its_window_with_a_fetch_button() {
    let mut driver = Driver::new();
    driver.click("File");
    driver.click("Fetch by profile ID");
    assert!(driver.shows("Fetch"));
}

fn fetch_window() -> Driver {
    let mut driver = Driver::new();
    driver.click("File");
    driver.click("Fetch by profile ID");
    driver
}

#[test]
fn test_236_plus_raises_the_number_of_matches_to_fetch_by_1() {
    let mut driver = fetch_window();
    driver.click("+");
    assert!(driver.shows("51"));
}

#[test]
fn test_237_minus_lowers_the_number_of_matches_to_fetch_by_1() {
    let mut driver = fetch_window();
    driver.click("-");
    assert!(driver.shows("49"));
}

#[test]
fn test_238_clicking_a_heading_sorts_the_list_by_its_column() {
    let mut driver = holding("sorted", &[3000, 1000]);
    driver.click("Length");
    assert_eq!(first_of(&driver, "00:00:01", "00:00:03"), "00:00:01");
}

#[test]
fn test_239_clicking_the_same_heading_again_reverses_the_sort() {
    let mut driver = holding("reversed", &[1000, 3000]);
    driver.click("Length");
    driver.click("Length ▲");
    assert_eq!(first_of(&driver, "00:00:01", "00:00:03"), "00:00:03");
}

#[test]
fn test_240_remove_on_a_row_removes_its_recording() {
    let mut driver = holding("removed", &[1000, 3000]);
    driver.click("Remove");
    assert!(driver.shows("1 match"));
}

#[test]
fn test_241_remove_selected_removes_the_ticked_recordings() {
    let mut driver = holding("ticked", &[1000, 3000]);
    let row = driver.place_of("00:00:01");
    driver.click_at(Pos2::new(driver.place_of("Remove selected").left(), row.center().y));
    driver.click("Remove selected");
    assert!(driver.shows("1 match"));
}

#[test]
fn test_242_selecting_a_row_shows_its_recording_in_the_detail_pane() {
    let mut driver = holding("selected", &[1000, 3000]);
    driver.click("00:00:01");
    assert!(driver.shows("Match"));
}

#[test]
fn test_243_a_file_that_cannot_be_loaded_is_named_in_a_message() {
    assert!(broken("broken_named").mentions("Could not load broken.aoe2record"));
}

#[test]
fn test_244_dismiss_errors_removes_the_error_messages() {
    let mut driver = broken("broken_dismissed");
    driver.click("Dismiss errors");
    assert!(!driver.mentions("Could not load"));
}

#[test]
fn test_245_ctrl_o_shows_the_choice_of_where_to_open_from() {
    let mut driver = Driver::new();
    driver.press(Key::O, Modifiers::CTRL);
    assert!(driver.shows("Previous downloads"));
}

#[test]
fn test_246_options_shows_the_choice_of_replacing_or_adding_recordings() {
    let mut driver = Driver::new();
    driver.click("Options");
    assert!(driver.shows("Add to the recordings held"));
}

#[test]
fn test_247_a_player_picked_in_the_averages_panel_is_counted_as_picked() {
    let mut driver = holding("picked", &[1000, 3000]);
    driver.click("0 picked");
    let alice = driver.texts().into_iter().rev().find(|(text, _)| text == "Alice").unwrap().1;
    driver.click_at(alice.center());
    assert!(driver.shows("1 picked"));
}

const DELAY: &str = "Wait between each match fetch";
const RETRY: &str = "Automatically wait and retry fetch for remaining recordings after HTTP 429";

fn options_window(delayed: bool) -> Driver {
    let mut driver = Driver::new();
    driver.click("Options");
    if delayed {
        driver.click(DELAY);
    }
    driver
}

#[test]
fn test_248_the_options_window_has_the_match_fetch_delay_checkbox() {
    assert!(options_window(false).shows(DELAY));
}

#[test]
fn test_249_the_match_fetch_delay_checkbox_is_unticked_when_no_setting_was_saved() {
    assert!(!Options::default().delay_on);
}

#[test]
fn test_250_the_match_fetch_delay_checkbox_stands_after_the_retry_checkbox() {
    assert_eq!(first_of(&options_window(false), DELAY, RETRY), RETRY);
}

#[test]
fn test_251_the_slider_shows_one_second_while_the_checkbox_is_ticked() {
    assert!(options_window(true).shows(" second"));
}

#[test]
fn test_252_no_slider_is_shown_while_the_match_fetch_delay_checkbox_is_unticked() {
    assert!(!options_window(false).mentions(" second"));
}

#[test]
fn test_253_the_slider_stands_after_the_match_fetch_delay_checkbox() {
    assert_eq!(first_of(&options_window(true), " second", DELAY), DELAY);
}
