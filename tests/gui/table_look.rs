#[path = "driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use aoe2_rec_parser::{Cell, Column, Display, Global, Icon, Recording, parse};
use driver::Driver;
use eframe::egui::Rect;
use synthetic::{Game, recording, sync};

const GREAT_WALL: u32 = 197;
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
fn test_142_a_ranked_of_ranked_has_the_icon_of_a_ranked_game() {
    assert_eq!(icon(of(Column::Ranked, &Game { ranked: 1, ..Game::default() })), "game_ranked.png");
}

#[test]
fn test_143_the_map_of_the_detail_pane_has_the_picture_of_that_map() {
    let map = Global::default().match_cells(&plain()).into_iter().find(|(label, _)| *label == "Map").unwrap().1;
    assert_eq!(icon(map), "rm_arabia.png");
}

#[test]
fn test_144_a_civilisation_of_the_player_table_has_the_picture_of_that_civilisation() {
    assert_eq!(icon(plain().players[0].civilization_cell()), "britons.png");
}

#[test]
fn test_145_a_map_without_a_picture_is_shown_by_its_name_alone() {
    let cell = of(Column::Map, &Game { map: GREAT_WALL, ..Game::default() });
    assert_eq!(cell, Cell { icon: None, text: String::from("Great Wall") });
}

#[test]
fn test_146_the_retry_checkbox_stands_under_the_header_of_the_rate_limits() {
    let driver = tab("Downloads");
    assert!(driver.place_of(RETRY).top() > driver.place_of(HEADER).bottom());
}

#[test]
fn test_147_the_column_checkboxes_stand_under_the_header_columns() {
    let driver = tab("Table");
    let highest = Column::ALL.iter().map(|column| checkbox(&driver, column.heading()).top()).fold(f32::MAX, f32::min);
    assert!(highest > driver.place_of("Columns").bottom());
}

#[test]
fn test_148_the_column_checkboxes_stand_in_two_columns() {
    let driver = tab("Table");
    let mut lefts: Vec<f32> = Column::ALL.iter().map(|c| checkbox(&driver, c.heading()).left()).collect();
    lefts.sort_by(f32::total_cmp);
    lefts.dedup_by(|a, b| (*a - *b).abs() < LETTER);
    assert_eq!(lefts.len(), 2);
}

#[test]
fn test_149_the_table_tab_has_the_header_display() {
    assert!(tab("Table").shows("Display"));
}

#[test]
fn test_150_the_drop_down_menu_of_display_has_its_three_choices() {
    let mut driver = tab("Table");
    driver.click("Icons & labels");
    let missing: Vec<&str> = Display::ALL.iter().map(|d| d.label()).filter(|label| !driver.shows(label)).collect();
    assert_eq!(missing, Vec::<&str>::new());
}

#[test]
fn test_161_report_player_shows_its_normal_icon() {
    assert_eq!(Icon::of_report(false, false).file(), "report_player_normal.png");
}

#[test]
fn test_162_report_player_shows_its_hover_icon_while_the_pointer_is_over_it() {
    assert_eq!(Icon::of_report(true, false).file(), "report_player_hover.png");
}

#[test]
fn test_163_report_player_shows_its_active_icon_while_pressed() {
    assert_eq!(Icon::of_report(true, true).file(), "report_player_active.png");
}
