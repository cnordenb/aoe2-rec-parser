#[path = "../gui/driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::PathBuf;

use aoe2_rec_parser::{Recording, Span, parse};
use driver::Driver;
use eframe::egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase, Vec2};
use synthetic::{Game, Slot, recording, resign, said, said_to, sync};

const FEUDAL: &str = "<player_id,1,0> advanced to the Feudal Age.";
const CASTLE: &str = "<player_id,1,0> advanced to the Castle Age.";
const RED: [u8; 3] = [0xFB, 0x00, 0x00];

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

#[test]
fn test_279_events_and_chat_messages_stand_in_the_order_of_their_times() {
    let found = lines(&[sync(1000), said(1, 1, "gl"), sync(1000), said(1, 0, FEUDAL), sync(1000), said(3, 1, "gg")]);
    assert_eq!(found[1], "[00:00:02] Alice advanced to the Feudal Age.");
}

#[test]
fn test_280_the_first_advance_is_to_the_age_after_the_starting_age() {
    let slots = vec![Slot::human(1, 2, "Alice"), Slot::human(2, 3, "Bob")];
    let file = recording(&Game { slots, starting_age: 4, ..Game::default() }, &[sync(1000), said(1, 0, CASTLE)]);
    let line: String = parse(&file).unwrap().chat_lines()[0].iter().map(|span| span.text.as_str()).collect();
    assert_eq!(line, "[00:00:01] Alice advanced to the Imperial Age.");
}

#[test]
fn test_281_the_player_a_chat_message_was_sent_to_is_in_that_players_colour() {
    assert_eq!(colour_of(&spans(&[sync(1000), said_to(1, 1 << 3, "psst")]), "Carol"), Some(RED));
}

#[test]
fn test_282_the_detail_pane_draws_an_event_in_its_chat() {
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
