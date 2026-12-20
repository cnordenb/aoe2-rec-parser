#[path = "driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::PathBuf;

use aoe2_rec_parser::{
    Collection, Column, Held, Mode, Selected, SteamId, TickBy, Violation, load_held, make_report, parse,
    players_csv, recordings_csv,
};
use driver::Driver;
use eframe::egui::{Key, Modifiers};
use synthetic::{Game, SAVE_20_16, Slot, recording, said, sync};

const ARENA: u32 = 29;
const FRANKS: u32 = 2;
const EMPIRE_WARS: u32 = 13;

fn arena() -> Game {
    Game { map: ARENA, ..Game::default() }
}

fn with_carol(game: Game) -> Game {
    Game { slots: vec![Slot::human(1, 2, "Alice"), Slot::human(3, 3, "Carol")], ..game }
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

fn stepped(selected: Option<usize>, down: bool) -> Option<usize> {
    let mut list = maps();
    list.selected = selected;
    list.step(down);
    list.selected
}

fn ticked_by(before: usize, shift: bool, ctrl: bool) -> Vec<bool> {
    let mut list = maps();
    list.toggle(before);
    list.tick_by(Column::Map, 0, TickBy::held(shift, ctrl).unwrap());
    list.recordings.iter().map(|held| held.ticked).collect()
}

fn saved(name: &str, game: &Game) -> Held {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("browsing").join("saved");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join(format!("{name}.aoe2record"));
    fs::write(&path, recording(game, &[sync(1000)])).unwrap();
    load_held(&path).unwrap()
}

fn hidden_ticked() -> Collection {
    let mut list = searching(&[Game::default(), arena()], "arabia");
    list.toggle(1);
    list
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

fn searched_window(dir: &str) -> Driver {
    let mut driver = holding(dir, &[(Game::default(), 1000), (arena(), 2000)]);
    driver.click("Search");
    driver.type_text("arena");
    driver
}

#[test]
fn test_334_the_down_arrow_key_selects_the_recording_below() {
    assert_eq!(arrowed("down", Key::ArrowDown, "00:00:09"), 2);
}

#[test]
fn test_335_the_up_arrow_key_selects_the_recording_above() {
    assert_eq!(arrowed("up", Key::ArrowUp, "00:00:05"), 2);
}

#[test]
fn test_336_the_down_arrow_key_keeps_the_last_recording_selected() {
    assert_eq!(stepped(Some(2), true), Some(2));
}

#[test]
fn test_337_the_up_arrow_key_keeps_the_first_recording_selected() {
    assert_eq!(stepped(Some(0), false), Some(0));
}

#[test]
fn test_338_the_down_arrow_key_selects_the_first_recording_when_none_is_selected() {
    assert_eq!(stepped(None, true), Some(0));
}

#[test]
fn test_339_the_up_arrow_key_selects_the_last_recording_when_none_is_selected() {
    assert_eq!(stepped(None, false), Some(2));
}

#[test]
fn test_349_a_click_with_shift_ticks_every_recording_with_that_value() {
    assert!(ticked_by(1, true, false)[2]);
}

#[test]
fn test_350_a_click_with_shift_unticks_every_other_recording() {
    assert!(!ticked_by(1, true, false)[1]);
}

#[test]
fn test_351_a_click_with_ctrl_ticks_every_recording_without_that_value() {
    assert!(ticked_by(0, false, true)[1]);
}

#[test]
fn test_352_a_click_with_ctrl_unticks_every_recording_with_that_value() {
    assert!(!ticked_by(0, false, true)[0]);
}

#[test]
fn test_353_a_click_with_ctrl_and_shift_ticks_every_recording_with_that_value() {
    assert!(ticked_by(1, true, true)[2]);
}

#[test]
fn test_354_a_click_with_ctrl_and_shift_leaves_the_other_recordings_as_they_were() {
    assert!(ticked_by(1, true, true)[1]);
}

#[test]
fn test_355_the_search_bar_stands_below_the_player_card() {
    let driver = Driver::new();
    assert!(driver.place_of("Search").top() > driver.place_of("No player selected").bottom());
}

#[test]
fn test_356_the_recording_list_shows_only_the_recordings_that_match() {
    assert!(!searched_window("matching").shows("Arabia"));
}

#[test]
fn test_357_an_empty_search_bar_shows_every_recording_held() {
    assert_eq!(maps().shown(), [0, 1, 2]);
}

#[test]
fn test_358_a_recording_matches_part_of_a_players_name() {
    assert_eq!(found(with_carol(Game::default()), "caro"), [1]);
}

#[test]
fn test_359_a_recording_matches_part_of_its_maps_name() {
    assert_eq!(found(arena(), "aren"), [1]);
}

#[test]
fn test_360_a_recording_matches_part_of_a_players_civilisation() {
    let slots = vec![Slot { civilization: FRANKS, ..Slot::human(1, 2, "Alice") }, Slot::human(2, 3, "Bob")];
    assert_eq!(found(Game { slots, ..Game::default() }, "frank"), [1]);
}

#[test]
fn test_361_a_recording_matches_part_of_the_text_of_a_chat_message() {
    let mut list = searching(&[Game::default()], "luck");
    list.accept(vec![Ok(held("chatty", &Game::default(), &[sync(1000), said(1, 1, "good luck")]))], Mode::Add);
    assert_eq!(list.shown(), [1]);
}

#[test]
fn test_362_a_recording_matches_part_of_its_game_version() {
    assert_eq!(searching(&[Game { save: SAVE_20_16, ..Game::default() }, Game::default()], "1858").shown(), [1]);
}

#[test]
fn test_363_a_match_takes_no_account_of_upper_and_lower_case() {
    assert_eq!(found(arena(), "ARENA"), [1]);
}

#[test]
fn test_364_a_recording_matches_part_of_its_game_type() {
    assert_eq!(found(Game { game_type: EMPIRE_WARS, ..Game::default() }, "ew"), [1]);
}

#[test]
fn test_365_a_recording_matches_part_of_its_team_format() {
    assert_eq!(found(Game { lock_teams: 0, ..Game::default() }, "diplomacy"), [1]);
}

#[test]
fn test_366_every_word_of_a_text_must_match() {
    let games = [arena(), with_carol(arena()), with_carol(Game::default())];
    assert_eq!(searching(&games, "arena carol").shown(), [1]);
}

#[test]
fn test_367_a_recording_that_the_search_bar_hides_stays_held() {
    assert_eq!(searching(&[Game::default(), arena()], "arena").recordings.len(), 2);
}

#[test]
fn test_368_the_footer_bar_shows_the_recordings_shown_and_held() {
    assert_eq!(searching(&[Game::default(), arena(), arena()], "arabia").footer(), "1/3 matches");
}

#[test]
fn test_369_the_averages_panel_takes_only_the_recordings_shown() {
    assert!(!searched_window("averaged").shows("Averages"));
}

#[test]
fn test_370_no_recording_is_selected_when_the_search_bar_hides_the_selected_one() {
    let mut list = searching(&[Game::default(), arena()], "arena");
    list.selected = Some(0);
    list.unselect_hidden();
    assert_eq!(list.selected, None);
}

#[test]
fn test_371_the_arrow_keys_pass_over_the_recordings_hidden() {
    let mut list = searching(&[Game::default(), arena(), Game::default()], "arabia");
    list.selected = Some(0);
    list.step(true);
    assert_eq!(list.selected, Some(2));
}

#[test]
fn test_372_the_empty_search_bar_shows_the_hint_search() {
    assert!(Driver::new().shows("Search"));
}

#[test]
fn test_373_remove_selected_removes_a_ticked_recording_that_is_hidden() {
    let mut list = hidden_ticked();
    list.remove_ticked();
    assert_eq!(list.recordings.len(), 1);
}

#[test]
fn test_374_export_recordings_gives_a_recording_that_is_hidden() {
    assert!(recordings_csv(&hidden_ticked().recordings).contains("Arena"));
}

#[test]
fn test_375_export_players_gives_the_players_of_a_recording_that_is_hidden() {
    let list = searching(&[Game::default(), with_carol(arena())], "arabia");
    assert!(players_csv(&list.recordings).contains("Carol"));
}

#[test]
fn test_376_a_custom_report_includes_a_ticked_recording_that_is_hidden() {
    let alice = Selected { name: Some(String::from("Alice")), profile_id: Some(1001) };
    let mut list = Collection::default();
    list.accept(vec![Ok(saved("shown", &Game::default())), Ok(saved("hidden", &arena()))], Mode::Replace);
    list.search = String::from("arabia");
    list.toggle(1);
    let report = make_report(&list.recordings, &alice, &SteamId::Missing, Violation::Custom, None);
    assert_eq!(report.unwrap().recordings.len(), 1);
}

#[test]
fn test_377_one_recording_held_is_one_of_one_match() {
    assert_eq!(searching(&[arena()], "arena").footer(), "1/1 match");
}

#[test]
fn test_434_the_search_bar_keeps_the_keyboard_when_the_detail_pane_goes() {
    let mut driver = holding("kept", &[(Game::default(), 1000), (arena(), 2000)]);
    driver.click("Arabia");
    driver.click("Search");
    driver.type_text("arena");
    driver.type_text("zzz");
    assert!(!driver.shows("Arena"));
}
