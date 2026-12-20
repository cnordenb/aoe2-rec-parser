#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::PathBuf;

use aoe2_rec_parser::{Collection, Mode, load_held, parse, raw_text};
use synthetic::{Game, action, cheat, command, postgame, recording, resign, said, sync};

const I_R_WINNER: u8 = 114;
const TIME_LEN: usize = "00:00:00.000".len();

fn file(operations: &[Vec<u8>]) -> Vec<u8> {
    recording(&Game { cheats: 1, ..Game::default() }, operations)
}

fn text(operations: &[Vec<u8>]) -> String {
    raw_text(&file(operations)).unwrap()
}

fn timed(line: &str) -> bool {
    line.as_bytes().get(TIME_LEN - 4) == Some(&b'.') && line.as_bytes().get(2) == Some(&b':')
}

fn body_lines(operations: &[Vec<u8>]) -> Vec<String> {
    text(operations).lines().skip_while(|line| *line != "Body").filter(|line| timed(line)).map(String::from).collect()
}

fn kinds(operations: &[Vec<u8>]) -> Vec<String> {
    let kind = |line: &String| line[TIME_LEN + 2..].split("  ").next().map(str::trim).map(String::from);
    body_lines(operations).iter().filter_map(kind).collect()
}

fn only(operation: Vec<u8>) -> String {
    body_lines(&[operation]).remove(0)
}

fn selected(name: &str) -> (Collection, Vec<u8>) {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("raw").join(name);
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("game.aoe2record");
    let bytes = file(&[sync(1000)]);
    fs::write(&path, &bytes).unwrap();
    let mut list = Collection::default();
    list.accept(vec![load_held(&path)], Mode::Replace);
    (list, bytes)
}

#[test]
fn test_214_the_raw_text_is_named_as_the_recording_with_the_ending_txt() {
    assert_eq!(selected("name").0.raw_export(0).unwrap().name, "game.txt");
}

#[test]
fn test_215_the_raw_text_starts_with_the_part_header() {
    assert_eq!(text(&[sync(1000)]).lines().next(), Some("Header"));
}

#[test]
fn test_216_the_part_header_gives_each_row_of_the_match_data() {
    let bytes = file(&[sync(1000)]);
    let raw = raw_text(&bytes).unwrap();
    let rows = parse(&bytes).unwrap().match_rows();
    let missing: Vec<String> = rows.iter().map(|(label, value)| format!("{label}: {value}")).collect();
    assert_eq!(missing.iter().filter(|row| !raw.lines().any(|line| line == *row)).count(), 0);
}

#[test]
fn test_217_the_part_header_gives_each_player_on_a_line() {
    assert_eq!(text(&[sync(1000)]).lines().filter(|line| line.starts_with("Player: ")).count(), 2);
}

#[test]
fn test_218_the_part_header_says_that_the_rest_is_left_out() {
    assert!(text(&[sync(1000)]).lines().any(|line| line == "The rest of the header is left out."));
}

#[test]
fn test_219_a_line_starts_with_the_game_time_of_its_operation() {
    assert!(body_lines(&[sync(1500), command(1)])[0].starts_with("00:00:01.500  "));
}

#[test]
fn test_220_a_line_names_the_kind_of_its_operation() {
    let found = kinds(&[command(1), said(1, 1, "gg"), postgame()]);
    assert_eq!(found, ["action", "chat", "postgame block"]);
}

#[test]
fn test_221_the_line_of_an_action_names_its_player() {
    assert!(only(command(1)).contains("  Alice  "));
}

#[test]
fn test_222_the_line_of_an_action_names_a_known_kind() {
    assert!(only(resign(2)).contains("  resign  "));
}

#[test]
fn test_223_the_line_of_an_action_gives_the_number_of_an_unknown_kind() {
    assert!(only(action(5)).contains("  kind 9  "));
}

#[test]
fn test_224_the_line_of_a_cheat_code_gives_its_text() {
    assert!(only(cheat(1, I_R_WINNER)).contains("  cheat code \"i r winner\"  "));
}

#[test]
fn test_225_the_line_of_the_postgame_block_gives_its_bytes() {
    assert!(only(postgame()).ends_with(" ce a4 59 b1 05 db 7b 43"));
}
