#[path = "driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::PathBuf;

use aoe2_rec_parser::{
    Collection, Column, Held, Mode, TickBy, parse,
};
use driver::Driver;
use eframe::egui::{Key, Modifiers};
use synthetic::{Game, SAVE_20_16, Slot, recording, sync};

const ARENA: u32 = 29;
const FRANKS: u32 = 2;
const EMPIRE_WARS: u32 = 13;

fn arena() -> Game {
    Game { map: ARENA, ..Game::default() }
}

fn held(file: &str, game: &Game, operations: &[Vec<u8>]) -> Held {
    let recording = parse(&recording(game, operations)).unwrap();
    Held { file: String::from(file), path: PathBuf::new(), recording, ticked: false, quoted: Vec::new() }
}

fn list(games: &[Game]) -> Collection {
    let mut list = Collection::default();
    let loaded = games.iter().enumerate().map(|(index, game)| Ok(held(&index.to_string(), game, &[sync(1000)])));
    list.accept(loaded.collect(), Mode::Replace);
    list
}

fn maps() -> Collection {
    list(&[Game::default(), arena(), Game::default()])
}

fn searching(games: &[Game], text: &str) -> Collection {
    let mut list = list(games);
    list.search = String::from(text);
    list
}

fn found(game: Game, text: &str) -> Vec<usize> {
    searching(&[Game::default(), game], text).shown()
}

fn ticked_by(before: usize, shift: bool, ctrl: bool) -> Vec<bool> {
    let mut list = maps();
    list.toggle(before);
    list.tick_by(Column::Map, 0, TickBy::held(shift, ctrl).unwrap());
    list.recordings.iter().map(|held| held.ticked).collect()
}

fn holding(dir: &str, games: &[(Game, u32)]) -> Driver {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("browsing").join(dir);
    fs::create_dir_all(&folder).unwrap();
    let write = |(index, (game, millis)): (usize, &(Game, u32))| {
        let path = folder.join(format!("game_{index}.aoe2record"));
        fs::write(&path, recording(game, &[sync(*millis)])).unwrap();
        path
    };
    let paths: Vec<PathBuf> = games.iter().enumerate().map(write).collect();
    let mut driver = Driver::new();
    driver.drop_files(&paths);
    assert!(driver.until_shown(&format!("{} matches", games.len())), "the dropped recordings were not held");
    driver
}

fn arrowed(dir: &str, key: Key, wanted: &str) -> usize {
    let mut driver = holding(dir, &[(Game::default(), 5000), (Game::default(), 9000)]);
    driver.press(key, Modifiers::NONE);
    driver.press(key, Modifiers::NONE);
    driver.texts().iter().filter(|(text, _)| text == wanted).count()
}

#[test]
fn test_155_the_down_arrow_key_selects_the_recording_below() {
    assert_eq!(arrowed("down", Key::ArrowDown, "00:00:09"), 2);
}

#[test]
fn test_156_the_up_arrow_key_selects_the_recording_above() {
    assert_eq!(arrowed("up", Key::ArrowUp, "00:00:05"), 2);
}

#[test]
fn test_164_a_click_with_shift_unticks_every_other_recording() {
    assert!(!ticked_by(1, true, false)[1]);
}

#[test]
fn test_165_a_click_with_ctrl_unticks_every_recording_with_that_value() {
    assert!(!ticked_by(0, false, true)[0]);
}

#[test]
fn test_166_a_click_with_ctrl_and_shift_leaves_the_other_recordings_as_they_were() {
    assert!(ticked_by(1, true, true)[1]);
}

#[test]
fn test_167_the_search_bar_stands_below_the_player_card() {
    let driver = Driver::new();
    assert!(driver.place_of("Search").top() > driver.place_of("No player selected").bottom());
}

#[test]
fn test_168_a_recording_matches_part_of_a_players_civilisation() {
    let slots = vec![Slot { civilization: FRANKS, ..Slot::human(1, 2, "Alice") }, Slot::human(2, 3, "Bob")];
    assert_eq!(found(Game { slots, ..Game::default() }, "frank"), [1]);
}

#[test]
fn test_169_a_recording_matches_part_of_its_game_version() {
    assert_eq!(searching(&[Game { save: SAVE_20_16, ..Game::default() }, Game::default()], "1858").shown(), [1]);
}

#[test]
fn test_170_a_recording_matches_part_of_its_game_type() {
    assert_eq!(found(Game { game_type: EMPIRE_WARS, ..Game::default() }, "ew"), [1]);
}

#[test]
fn test_171_a_recording_matches_part_of_its_team_format() {
    assert_eq!(found(Game { lock_teams: 0, ..Game::default() }, "diplomacy"), [1]);
}

#[test]
fn test_172_no_recording_is_selected_when_the_search_bar_hides_the_selected_one() {
    let mut list = searching(&[Game::default(), arena()], "arena");
    list.selected = Some(0);
    list.unselect_hidden();
    assert_eq!(list.selected, None);
}

#[test]
fn test_173_one_recording_held_is_one_of_one_match() {
    assert_eq!(searching(&[arena()], "arena").footer(), "1/1 match");
}
