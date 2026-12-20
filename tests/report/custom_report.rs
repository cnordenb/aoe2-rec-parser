#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::path::PathBuf;

use aoe2_rec_parser::{Held, Report, Selected, SteamId, Violation, load_held, make_report};
use synthetic::{Game, recording, resign, sync};

const LONG: u32 = 900_000;

fn folder(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("custom").join(name)
}

fn saved(dir: &str, name: &str, game: &Game, operations: &[Vec<u8>]) -> Held {
    let path = folder(dir).join(format!("{name}.aoe2record"));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, recording(game, operations)).unwrap();
    load_held(&path).unwrap()
}

fn ticked(held: Held) -> Held {
    Held { ticked: true, ..held }
}

fn ranked_at(time: u32) -> Game {
    Game { ranked: 1, timestamp: time, ..Game::default() }
}

fn alice() -> Selected {
    Selected { name: Some(String::from("Alice")), profile_id: Some(1001) }
}

fn custom(held: &[Held]) -> Result<Report, String> {
    make_report(held, &alice(), &SteamId::Missing, Violation::Custom, None)
}

fn one_ticked(dir: &str) -> Report {
    custom(&[ticked(saved(dir, "AgeIIDE_Replay_42", &ranked_at(1_761_902_529), &[sync(LONG), resign(2)]))]).unwrap()
}

#[test]
fn test_101_custom_says_the_matches_are_attached_in_the_zip_files() {
    let expected = "The following concerned matches are attached in replay_files.zip.";
    assert_eq!(one_ticked("attached").body.lines().nth(2), Some(expected));
}

#[test]
fn test_102_custom_with_no_ticked_match_of_the_player_says_so() {
    let held = [saved("none", "a", &ranked_at(0), &[sync(LONG)])];
    assert_eq!(custom(&held).unwrap_err(), "no ticked matches with the selected player");
}

#[test]
fn test_103_custom_leaves_the_subject_empty() {
    assert_eq!(one_ticked("subject").subject, "");
}

#[test]
fn test_104_elo_deflation_has_its_tooltip() {
    let expected = "Report the ranked matches shorter than 10 minutes that the reported player lost.";
    assert_eq!(Violation::EloDeflation.tooltip(), expected);
}

#[test]
fn test_105_disconnect_abuse_has_its_tooltip() {
    let expected = "Report every ranked match found with no recorded winner in which the reported player played.";
    assert_eq!(Violation::DisconnectAbuse.tooltip(), expected);
}

#[test]
fn test_106_custom_has_its_tooltip() {
    assert_eq!(Violation::Custom.tooltip(), "Report the ticked matches in which the reported player played.");
}
