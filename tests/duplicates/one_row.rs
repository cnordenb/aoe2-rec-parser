#[path = "../gui/driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::PathBuf;

use aoe2_rec_parser::gui::dialogs::options::Options;
use aoe2_rec_parser::{Arrived, Collection, Held, Mode, Selected, load_held};
use driver::Driver;
use synthetic::{Game, recording, sync};

const PLAYED: u32 = 1_700_000_000;

fn saved(dir: &str, name: &str, game: &Game) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("duplicates").join(dir);
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join(format!("{name}.aoe2record"));
    fs::write(&path, recording(game, &[sync(1000)])).unwrap();
    path
}

fn played(timestamp: u32) -> Game {
    Game { timestamp, ..Game::default() }
}

fn held(dir: &str, name: &str, game: &Game) -> Held {
    load_held(&saved(dir, name, game)).unwrap()
}

fn holding(dir: &str, single: bool, second: &Game) -> Collection {
    let mut list = Collection::default();
    list.single = single;
    list.accept(vec![Ok(held(dir, "first", &played(PLAYED)))], Mode::Add);
    list.accept(vec![Ok(held(dir, "second", second))], Mode::Add);
    list
}

fn files(list: &Collection) -> Vec<&str> {
    list.recordings.iter().map(|held| held.file.as_str()).collect()
}

#[test]
fn test_254_only_one_of_two_duplicates_dropped_together_is_loaded() {
    let mut driver = Driver::with(Options::default());
    let game = played(PLAYED);
    driver.drop_files(&[saved("together", "first", &game), saved("together", "second", &game)]);
    assert!(driver.until_shown("1 match"));
}

#[test]
fn test_255_a_duplicate_replaced_gives_no_message() {
    assert!(!holding("silent", true, &played(PLAYED)).has_messages());
}

#[test]
fn test_256_a_recording_fetched_takes_the_place_of_its_duplicate() {
    let mut list = Collection::default();
    list.single = true;
    list.accept(vec![Ok(held("fetched", "first", &played(PLAYED)))], Mode::Add);
    list.start_fetch(Mode::Add);
    let player = Selected { name: None, profile_id: Some(1001) };
    list.arrive(Arrived { held: held("fetched", "second", &played(PLAYED)), player, unlimited: false });
    assert_eq!(files(&list), ["second.aoe2record"]);
}

#[test]
fn test_257_the_table_tab_has_the_checkbox_allow_duplicate_matches_in_the_table() {
    let mut driver = Driver::new();
    driver.click("Options");
    driver.click("Table");
    assert!(driver.shows("Allow duplicate matches in the table"));
}

#[test]
fn test_258_a_recording_played_at_another_time_is_no_duplicate() {
    assert_eq!(holding("dated", true, &played(PLAYED + 1)).recordings.len(), 2);
}
