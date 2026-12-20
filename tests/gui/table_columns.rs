#[path = "driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::path::PathBuf;

use aoe2_rec_parser::gui::dialogs::options::Options;
use aoe2_rec_parser::{Cell, Collection, Column, Held, Mode, Recording, Selected, parse, recordings_csv};
use driver::Driver;
use synthetic::{Game, command, recording, resign, said, sync};

const BOB_RESIGNS: u8 = 2;

fn read(operations: &[Vec<u8>]) -> Recording {
    parse(&recording(&Game::default(), operations)).unwrap()
}

fn chatted() -> Recording {
    read(&[sync(1000), said(1, 1, "gg")])
}

fn player(name: &str, profile: u32) -> Selected {
    Selected { name: Some(String::from(name)), profile_id: Some(profile) }
}

fn cell_of(column: Column, operations: &[Vec<u8>], name: &str, profile: u32) -> Cell {
    column.cell(&read(operations), Some(&player(name, profile)))
}

fn outcome(name: &str, profile: u32) -> Cell {
    cell_of(Column::Outcome, &[sync(1000), resign(BOB_RESIGNS)], name, profile)
}

fn held(file: &str, commands: usize) -> Held {
    let mut operations = vec![sync(60_000)];
    operations.resize(commands + 1, command(1));
    let recording = read(&operations);
    Held { file: String::from(file), path: PathBuf::new(), recording, ticked: false, quoted: Vec::new() }
}

fn table_tab() -> Driver {
    let mut driver = Driver::new();
    driver.click("Options");
    driver.click("Table");
    driver
}

fn shown_times(driver: &Driver, wanted: &str) -> usize {
    driver.texts().iter().filter(|(text, _)| text == wanted).count()
}

#[test]
fn test_133_exported_recordings_give_has_chats() {
    let held = Held { recording: chatted(), ..held("a", 0) };
    assert!(recordings_csv(&[held]).trim_end().ends_with(",Yes"));
}

#[test]
fn test_134_outcome_is_victory_for_a_recording_the_selected_player_won() {
    assert_eq!(outcome("Alice", 1001).text, "Victory");
}

#[test]
fn test_135_outcome_is_defeat_for_a_recording_the_selected_player_lost() {
    assert_eq!(outcome("Bob", 1002).text, "Defeat");
}

#[test]
fn test_136_outcome_is_n_a_when_the_selected_player_neither_won_nor_lost() {
    assert_eq!(cell_of(Column::Outcome, &[sync(1000)], "Alice", 1001).text, "N/A");
}

#[test]
fn test_137_apm_shows_the_apm_of_the_selected_player() {
    let operations = [sync(60_000), command(1), command(1), command(1)];
    assert_eq!(cell_of(Column::Apm, &operations, "Alice", 1001).text, "5");
}

#[test]
fn test_138_downloads_is_the_tab_shown_when_the_options_window_is_opened() {
    let mut driver = table_tab();
    driver.click("Options");
    assert!(driver.shows("New recordings:"));
}

#[test]
fn test_139_a_column_is_not_shown_while_its_checkbox_is_unticked() {
    let mut driver = table_tab();
    let checkbox = driver.texts().into_iter().rev().find(|(text, _)| text == "Map").unwrap().1;
    driver.click_at(checkbox.center());
    assert_eq!(shown_times(&driver, "Map"), 1);
}

#[test]
fn test_140_game_version_is_hidden_when_no_setting_was_saved() {
    assert!(Options::default().hidden.contains(&Column::GameVersion));
}

fn first_by_outcome(resigners: [Option<u8>; 2]) -> String {
    let game = |(index, resigner): (usize, &Option<u8>)| {
        let operations: Vec<Vec<u8>> = std::iter::once(sync(60_000)).chain(resigner.map(resign)).collect();
        Ok(Held { recording: read(&operations), ..held(&index.to_string(), 0) })
    };
    let mut list = Collection::default();
    list.accept(resigners.iter().enumerate().map(game).collect(), Mode::Replace);
    list.pick(player("Alice", 1001));
    list.sort(Column::Outcome);
    list.recordings[0].file.clone()
}

#[test]
fn test_158_sorting_by_outcome_puts_victory_before_defeat() {
    assert_eq!(first_by_outcome([Some(1), Some(BOB_RESIGNS)]), "1");
}

#[test]
fn test_159_sorting_by_outcome_puts_defeat_before_n_a() {
    assert_eq!(first_by_outcome([None, Some(1)]), "1");
}

#[test]
fn test_160_the_apm_of_the_player_table_is_n_a_for_a_recording_under_ten_seconds() {
    let short = read(&[sync(9_999), command(1)]);
    assert_eq!(short.apm(&short.players[0]), None);
}
