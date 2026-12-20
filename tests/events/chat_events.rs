#[path = "../gui/driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::PathBuf;

use aoe2_rec_parser::{Column, Recording, Selected, Span, chat_log, load_held, parse};
use driver::Driver;
use eframe::egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase, Vec2};
use synthetic::{Game, Slot, recording, resign, said, said_to, sync};

const FEUDAL: &str = "<player_id,1,0> advanced to the Feudal Age.";
const CASTLE: &str = "<player_id,1,0> advanced to the Castle Age.";
const RED: [u8; 3] = [0xFB, 0x00, 0x00];
const GREEN: [u8; 3] = [0x00, 0xFB, 0x00];

fn game(operations: &[Vec<u8>]) -> Vec<u8> {
    let slots = vec![Slot::human(1, 2, "Alice"), Slot::human(2, 2, "Carol"), Slot::human(3, 3, "Bob")];
    recording(&Game { slots, ..Game::default() }, operations)
}

fn read(operations: &[Vec<u8>]) -> Recording {
    parse(&game(operations)).unwrap()
}

fn lines(operations: &[Vec<u8>]) -> Vec<String> {
    let text = |line: &Vec<Span>| line.iter().map(|span| span.text.as_str()).collect::<String>();
    read(operations).chat_lines().iter().map(text).collect()
}

fn spans(operations: &[Vec<u8>]) -> Vec<Span> {
    read(operations).chat_lines().remove(0)
}

fn colour_of(spans: &[Span], text: &str) -> Option<[u8; 3]> {
    spans.iter().find(|span| span.text == text).unwrap().colour
}

fn colour_in_the_file(name: &str) -> String {
    let file = fs::read_to_string("assets/ui/colours/player_colours.csv").unwrap();
    let row = file.lines().find(|line| line.split(',').nth(1) == Some(name)).unwrap();
    row.split(',').nth(2).unwrap().trim().to_ascii_uppercase()
}

#[test]
fn test_582_the_chat_shows_an_advance_as_an_event() {
    assert_eq!(lines(&[sync(1000), said(1, 0, FEUDAL)]), ["[00:00:01] Alice advanced to the Feudal Age."]);
}

#[test]
fn test_583_the_chat_shows_a_resignation_as_an_event() {
    assert_eq!(lines(&[sync(61_000), resign(3)]), ["[00:01:01] Bob resigned."]);
}

#[test]
fn test_584_events_and_chat_messages_stand_in_the_order_of_their_times() {
    let found = lines(&[sync(1000), said(1, 1, "gl"), sync(1000), said(1, 0, FEUDAL), sync(1000), said(3, 1, "gg")]);
    assert_eq!(found[1], "[00:00:02] Alice advanced to the Feudal Age.");
}

#[test]
fn test_585_an_advance_noticed_in_another_language_is_written_in_english() {
    let found = lines(&[sync(1000), said(1, 0, "<player_id,1,0> 升級至 封建時代。")]);
    assert_eq!(found, ["[00:00:01] Alice advanced to the Feudal Age."]);
}

#[test]
fn test_586_a_players_second_advance_is_to_the_age_after_the_first() {
    let found = lines(&[sync(1000), said(1, 0, FEUDAL), sync(1000), said(1, 0, FEUDAL)]);
    assert_eq!(found[1], "[00:00:02] Alice advanced to the Castle Age.");
}

#[test]
fn test_587_the_first_advance_is_to_the_age_after_the_starting_age() {
    let slots = vec![Slot::human(1, 2, "Alice"), Slot::human(2, 3, "Bob")];
    let file = recording(&Game { slots, starting_age: 4, ..Game::default() }, &[sync(1000), said(1, 0, CASTLE)]);
    let line: String = parse(&file).unwrap().chat_lines()[0].iter().map(|span| span.text.as_str()).collect();
    assert_eq!(line, "[00:00:01] Alice advanced to the Imperial Age.");
}

#[test]
fn test_588_has_chats_is_no_for_a_recording_with_events_and_no_chat_message() {
    assert_eq!(Column::HasChats.value(&read(&[sync(1000), said(1, 0, FEUDAL), resign(3)]), None), "No");
}

#[test]
fn test_589_the_chat_messages_of_the_report_window_hold_no_events() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("events");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("report.aoe2record");
    fs::write(&path, game(&[sync(1000), said(1, 0, FEUDAL), said(1, 1, "gg"), resign(1)])).unwrap();
    let held = [load_held(&path).unwrap()];
    let alice = Selected { name: Some(String::from("Alice")), profile_id: Some(1001) };
    assert_eq!(chat_log(&held, &alice)[0].lines.len(), 1);
}

#[test]
fn test_590_the_text_of_an_event_is_in_the_colour_of_its_player() {
    assert_eq!(colour_of(&spans(&[sync(1000), resign(3)]), "Bob resigned."), Some(GREEN));
}

#[test]
fn test_591_the_time_of_an_event_is_in_the_colour_of_other_text() {
    assert_eq!(colour_of(&spans(&[sync(1000), resign(3)]), "[00:00:01] "), None);
}

#[test]
fn test_592_the_sender_of_a_chat_message_is_in_the_senders_colour() {
    assert_eq!(colour_of(&spans(&[sync(1000), said(3, 1, "gg")]), "Bob"), Some(GREEN));
}

#[test]
fn test_593_the_player_a_chat_message_was_sent_to_is_in_that_players_colour() {
    assert_eq!(colour_of(&spans(&[sync(1000), said_to(1, 1 << 3, "psst")]), "Carol"), Some(RED));
}

#[test]
fn test_594_a_player_colour_is_the_colour_the_file_gives() {
    let slots = vec![Slot::human(5, 2, "Alice"), Slot::human(2, 3, "Bob")];
    let file = recording(&Game { slots, ..Game::default() }, &[sync(1000), resign(5)]);
    let [red, green, blue] = colour_of(&parse(&file).unwrap().chat_lines()[0], "Alice resigned.").unwrap();
    assert_eq!(format!("{red:02X}{green:02X}{blue:02X}"), colour_in_the_file("cyan"));
}

#[test]
fn test_595_the_detail_pane_draws_an_event_in_its_chat() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("events");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("drawn.aoe2record");
    fs::write(&path, game(&[sync(1000), resign(3)])).unwrap();
    let mut driver = Driver::new();
    driver.drop_files(&[path]);
    driver.until_shown("1 match");
    driver.click("00:00:01");
    let over = driver.place_of("Players").center();
    let (unit, delta) = (MouseWheelUnit::Point, Vec2::new(0.0, -2000.0));
    let (phase, source, modifiers) = (TouchPhase::Move, MouseWheelSource::Unknown, Modifiers::NONE);
    let wheel = Event::MouseWheel { unit, delta, phase, source, modifiers };
    driver.frame_with(vec![Event::PointerMoved(over), wheel], Vec::new());
    driver.frames(20);
    assert!(driver.shows("[00:00:01] Bob resigned."));
}
