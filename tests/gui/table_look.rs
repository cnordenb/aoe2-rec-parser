#[path = "driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use aoe2_rec_parser::gui::dialogs::options::Options;
use aoe2_rec_parser::{Cell, Column, Display, Global, Icon, Recording, Selected, parse};
use driver::Driver;
use eframe::egui::Rect;
use synthetic::{Game, Slot, recording, said, sync};

const GREAT_WALL: u32 = 197;
const UNKNOWN: u32 = 999;
const RETRY: &str = "Automatically wait and retry fetch for remaining recordings after HTTP 429";
const LETTER: f32 = 10.0;
const HEADER: &str = "Respecting API rate limits";

fn read(game: &Game, operations: &[Vec<u8>]) -> Recording {
    parse(&recording(game, operations)).unwrap()
}

fn plain() -> Recording {
    read(&Game::default(), &[sync(1000)])
}

fn icon(cell: Cell) -> &'static str {
    cell.icon.map(|icon| icon.file()).unwrap_or_default()
}

fn of(column: Column, game: &Game) -> Cell {
    column.cell(&read(game, &[sync(1000)]), None)
}

fn playing(civilization: u32) -> Recording {
    let slots = vec![Slot { civilization, ..Slot::human(1, 2, "Alice") }, Slot::human(2, 3, "Bob")];
    read(&Game { slots, ..Game::default() }, &[sync(1000)])
}

fn civilisation(name: &str, profile: u32) -> Cell {
    let player = Selected { name: Some(String::from(name)), profile_id: Some(profile) };
    Column::Civilisation.cell(&plain(), Some(&player))
}

fn chats() -> Cell {
    Column::HasChats.cell(&read(&Game::default(), &[sync(1000), said(1, 1, "gg")]), None)
}

fn tab(name: &str) -> Driver {
    let mut driver = Driver::new();
    driver.click("Options");
    driver.click(name);
    driver
}

fn checkbox(driver: &Driver, heading: &str) -> Rect {
    driver.texts().into_iter().rev().find(|(text, _)| text == heading).unwrap().1
}

#[test]
fn test_301_a_no_of_drop_disconnect_has_the_icon_of_a_good_connection() {
    let played = Recording { dropped: Some(false), ..plain() };
    assert_eq!(icon(Column::DropDisconnect.cell(&played, None)), "connect_good.png");
}

#[test]
fn test_302_a_yes_of_drop_disconnect_has_the_icon_of_a_very_slow_connection() {
    let dropped = Recording { dropped: Some(true), ..plain() };
    assert_eq!(icon(Column::DropDisconnect.cell(&dropped, None)), "connect_very_slow.png");
}

#[test]
fn test_303_a_ranked_of_ranked_has_the_icon_of_a_ranked_game() {
    assert_eq!(icon(of(Column::Ranked, &Game { ranked: 1, ..Game::default() })), "game_ranked.png");
}

#[test]
fn test_304_an_unranked_of_ranked_has_the_icon_of_an_unranked_game() {
    assert_eq!(icon(of(Column::Ranked, &Game::default())), "game_unranked.png");
}

#[test]
fn test_305_a_map_of_the_recording_list_has_the_picture_of_that_map() {
    assert_eq!(icon(of(Column::Map, &Game::default())), "rm_arabia.png");
}

#[test]
fn test_306_the_map_of_the_detail_pane_has_the_picture_of_that_map() {
    let map = Global::default().match_cells(&plain()).into_iter().find(|(label, _)| *label == "Map").unwrap().1;
    assert_eq!(icon(map), "rm_arabia.png");
}

#[test]
fn test_307_a_civilisation_of_the_player_table_has_the_picture_of_that_civilisation() {
    assert_eq!(icon(plain().players[0].civilization_cell()), "britons.png");
}

#[test]
fn test_308_a_map_without_a_picture_is_shown_by_its_name_alone() {
    let cell = of(Column::Map, &Game { map: GREAT_WALL, ..Game::default() });
    assert_eq!(cell, Cell { icon: None, text: String::from("Great Wall") });
}

#[test]
fn test_309_a_civilisation_without_a_picture_is_shown_by_its_name_alone() {
    let cell = playing(UNKNOWN).players[0].civilization_cell();
    assert_eq!(cell, Cell { icon: None, text: String::from("N/A") });
}

#[test]
fn test_310_the_downloads_tab_has_the_header_of_the_rate_limits() {
    assert!(tab("Downloads").shows(HEADER));
}

#[test]
fn test_311_the_retry_checkbox_stands_under_the_header_of_the_rate_limits() {
    let driver = tab("Downloads");
    assert!(driver.place_of(RETRY).top() > driver.place_of(HEADER).bottom());
}

#[test]
fn test_312_the_wait_checkbox_stands_under_the_header_of_the_rate_limits() {
    let driver = tab("Downloads");
    assert!(driver.place_of("Wait between each match fetch").top() > driver.place_of(HEADER).bottom());
}

#[test]
fn test_313_the_table_tab_has_the_header_columns() {
    assert!(tab("Table").shows("Columns"));
}

#[test]
fn test_314_the_column_checkboxes_stand_under_the_header_columns() {
    let driver = tab("Table");
    let highest = Column::ALL.iter().map(|column| checkbox(&driver, column.heading()).top()).fold(f32::MAX, f32::min);
    assert!(highest > driver.place_of("Columns").bottom());
}

#[test]
fn test_315_the_column_checkboxes_stand_in_two_columns() {
    let driver = tab("Table");
    let mut lefts: Vec<f32> = Column::ALL.iter().map(|c| checkbox(&driver, c.heading()).left()).collect();
    lefts.sort_by(f32::total_cmp);
    lefts.dedup_by(|a, b| (*a - *b).abs() < LETTER);
    assert_eq!(lefts.len(), 2);
}

#[test]
fn test_316_the_table_tab_has_the_header_display() {
    assert!(tab("Table").shows("Display"));
}

#[test]
fn test_317_the_drop_down_menu_of_display_has_its_three_choices() {
    let mut driver = tab("Table");
    driver.click("Icons & labels");
    let missing: Vec<&str> = Display::ALL.iter().map(|d| d.label()).filter(|label| !driver.shows(label)).collect();
    assert_eq!(missing, Vec::<&str>::new());
}

#[test]
fn test_318_display_is_icons_and_labels_when_no_setting_was_saved() {
    assert_eq!(Options::default().display.label(), "Icons & labels");
}

#[test]
fn test_319_icons_and_labels_shows_the_icon_followed_by_the_label() {
    assert_eq!(Display::IconsAndLabels.of(chats()), chats());
}

#[test]
fn test_320_icons_shows_the_icon_alone() {
    assert_eq!(Display::Icons.of(chats()), Cell { text: String::new(), ..chats() });
}

#[test]
fn test_321_labels_shows_the_label_alone() {
    assert_eq!(Display::Labels.of(chats()), Cell { icon: None, ..chats() });
}

#[test]
fn test_322_a_value_without_an_icon_is_shown_as_its_label_with_icons() {
    assert_eq!(Display::Icons.of(of(Column::Length, &Game::default())).text, "00:00:01");
}

#[test]
fn test_323_civilisation_is_a_column_while_a_player_is_selected() {
    assert!(Column::shown(true, &[]).contains(&Column::Civilisation));
}

#[test]
fn test_324_civilisation_is_no_column_while_no_player_is_selected() {
    assert!(!Column::shown(false, &[]).contains(&Column::Civilisation));
}

#[test]
fn test_325_civilisation_stands_directly_after_apm() {
    assert!(Column::shown(true, &[]).windows(2).any(|pair| pair == [Column::Apm, Column::Civilisation]));
}

#[test]
fn test_326_civilisation_shows_the_civilisation_of_the_selected_player() {
    assert_eq!(civilisation("Alice", 1001).text, "Britons");
}

#[test]
fn test_327_civilisation_is_empty_for_a_recording_the_selected_player_did_not_play_in() {
    assert_eq!(civilisation("Carol", 77), Cell { icon: None, text: String::new() });
}

#[test]
fn test_328_a_civilisation_of_the_column_has_the_picture_of_that_civilisation() {
    assert_eq!(icon(civilisation("Alice", 1001)), "britons.png");
}

#[test]
fn test_346_report_player_shows_its_normal_icon() {
    assert_eq!(Icon::of_report(false, false).file(), "report_player_normal.png");
}

#[test]
fn test_347_report_player_shows_its_hover_icon_while_the_pointer_is_over_it() {
    assert_eq!(Icon::of_report(true, false).file(), "report_player_hover.png");
}

#[test]
fn test_348_report_player_shows_its_active_icon_while_pressed() {
    assert_eq!(Icon::of_report(true, true).file(), "report_player_active.png");
}
