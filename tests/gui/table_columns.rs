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

fn icon(cell: Cell) -> &'static str {
    cell.icon.map(|icon| icon.file()).unwrap_or_default()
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
fn test_272_has_chats_is_yes_for_a_recording_with_a_chat_message() {
    assert_eq!(Column::HasChats.value(&chatted(), None), "Yes");
}

#[test]
fn test_273_has_chats_is_no_for_a_recording_without_a_chat_message() {
    assert_eq!(Column::HasChats.value(&read(&[sync(1000)]), None), "No");
}

#[test]
fn test_274_a_yes_of_has_chats_has_the_icon_of_chat_on() {
    assert_eq!(icon(Column::HasChats.cell(&chatted(), None)), "chat_on_normal.png");
}

#[test]
fn test_275_a_no_of_has_chats_has_the_icon_of_chat_off() {
    assert_eq!(icon(Column::HasChats.cell(&read(&[sync(1000)]), None)), "chat_off_normal.png");
}

#[test]
fn test_276_exported_recordings_give_has_chats() {
    let held = Held { recording: chatted(), ..held("a", 0) };
    assert!(recordings_csv(&[held]).trim_end().ends_with(",Yes"));
}

#[test]
fn test_277_outcome_is_a_column_while_a_player_is_selected() {
    assert!(Column::shown(true, &[]).contains(&Column::Outcome));
}

#[test]
fn test_278_apm_is_a_column_while_a_player_is_selected() {
    assert!(Column::shown(true, &[]).contains(&Column::Apm));
}

#[test]
fn test_279_outcome_is_no_column_while_no_player_is_selected() {
    assert!(!Column::shown(false, &[]).contains(&Column::Outcome));
}

#[test]
fn test_280_apm_is_no_column_while_no_player_is_selected() {
    assert!(!Column::shown(false, &[]).contains(&Column::Apm));
}

#[test]
fn test_281_outcome_is_victory_for_a_recording_the_selected_player_won() {
    assert_eq!(outcome("Alice", 1001).text, "Victory");
}

#[test]
fn test_282_outcome_is_defeat_for_a_recording_the_selected_player_lost() {
    assert_eq!(outcome("Bob", 1002).text, "Defeat");
}

#[test]
fn test_283_outcome_is_n_a_when_the_selected_player_neither_won_nor_lost() {
    assert_eq!(cell_of(Column::Outcome, &[sync(1000)], "Alice", 1001).text, "N/A");
}

#[test]
fn test_284_a_victory_has_the_icon_of_the_winner() {
    assert_eq!(icon(outcome("Alice", 1001)), "winner.png");
}

#[test]
fn test_285_a_defeat_has_the_icon_of_the_defeated() {
    assert_eq!(icon(outcome("Bob", 1002)), "defeated.png");
}

#[test]
fn test_286_an_n_a_has_the_icon_of_not_available() {
    assert_eq!(icon(cell_of(Column::Outcome, &[sync(1000)], "Alice", 1001)), "not_available.png");
}

#[test]
fn test_287_apm_shows_the_apm_of_the_selected_player() {
    let operations = [sync(60_000), command(1), command(1), command(1)];
    assert_eq!(cell_of(Column::Apm, &operations, "Alice", 1001).text, "5");
}

#[test]
fn test_288_apm_is_empty_for_a_recording_the_selected_player_did_not_play_in() {
    assert_eq!(cell_of(Column::Apm, &[sync(60_000)], "Carol", 77).text, "");
}

#[test]
fn test_289_game_version_shows_the_build_that_saved_the_recording() {
    assert_eq!(Column::GameVersion.value(&read(&[sync(1000)]), None), "185872");
}

#[test]
fn test_290_the_options_window_has_the_tab_downloads() {
    let mut driver = Driver::new();
    driver.click("Options");
    assert!(driver.shows("Downloads"));
}

#[test]
fn test_291_the_options_window_has_the_tab_table() {
    let mut driver = Driver::new();
    driver.click("Options");
    assert!(driver.shows("Table"));
}

#[test]
fn test_292_downloads_is_the_tab_shown_when_the_options_window_is_opened() {
    let mut driver = table_tab();
    driver.click("Options");
    assert!(driver.shows("New recordings:"));
}

#[test]
fn test_293_the_settings_stand_in_the_downloads_tab_only() {
    assert!(!table_tab().shows("New recordings:"));
}

#[test]
fn test_294_the_table_tab_has_a_checkbox_labelled_with_each_heading() {
    let driver = table_tab();
    let missing: Vec<&str> = Column::ALL.iter().map(|c| c.heading()).filter(|h| !driver.shows(h)).collect();
    assert_eq!(missing, Vec::<&str>::new());
}

#[test]
fn test_295_a_column_is_not_shown_while_its_checkbox_is_unticked() {
    let mut driver = table_tab();
    let checkbox = driver.texts().into_iter().rev().find(|(text, _)| text == "Map").unwrap().1;
    driver.click_at(checkbox.center());
    assert_eq!(shown_times(&driver, "Map"), 1);
}

#[test]
fn test_296_game_version_is_hidden_when_no_setting_was_saved() {
    assert!(Options::default().hidden.contains(&Column::GameVersion));
}

#[test]
fn test_297_sorting_by_apm_orders_by_number() {
    let mut list = Collection::default();
    list.accept(vec![Ok(held("many", 12)), Ok(held("few", 3))], Mode::Replace);
    list.pick(player("Alice", 1001));
    list.sort(Column::Apm);
    assert_eq!(list.recordings[0].file, "few");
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
fn test_342_sorting_by_outcome_puts_victory_before_defeat() {
    assert_eq!(first_by_outcome([Some(1), Some(BOB_RESIGNS)]), "1");
}

#[test]
fn test_343_sorting_by_outcome_puts_defeat_before_n_a() {
    assert_eq!(first_by_outcome([None, Some(1)]), "1");
}

#[test]
fn test_344_the_apm_of_the_player_table_is_n_a_for_a_recording_under_ten_seconds() {
    let short = read(&[sync(9_999), command(1)]);
    assert_eq!(short.apm(&short.players[0]), None);
}

#[test]
fn test_345_the_apm_of_the_column_is_n_a_for_a_recording_under_ten_seconds() {
    assert_eq!(cell_of(Column::Apm, &[sync(9_999), command(1)], "Alice", 1001).text, "N/A");
}
