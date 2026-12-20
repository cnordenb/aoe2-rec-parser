#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::path::PathBuf;

use aoe2_rec_parser::{Held, Report, Selected, SteamId, Violation, load_held, make_in_steps, make_report};
use synthetic::{Game, recording, resign, sync};

const SHORT: u32 = 60_000;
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
fn test_214_disconnect_abuse_includes_only_ranked_matches() {
    let unranked = saved("dc", "a", &Game::default(), &[sync(SHORT)]);
    let mut held = [unranked, saved("dc", "b", &ranked_at(0), &[sync(SHORT)])];
    held.iter_mut().for_each(|held| held.recording.dropped = Some(true));
    let report = make_report(&held, &alice(), &SteamId::Missing, Violation::DisconnectAbuse, None).unwrap();
    assert_eq!(report.recordings.len(), 1);
}

#[test]
fn test_215_custom_includes_only_the_ticked_recordings() {
    let tick = ticked(saved("ticked", "a", &ranked_at(0), &[sync(LONG)]));
    let held = [tick, saved("ticked", "b", &Game::default(), &[])];
    assert_eq!(custom(&held).unwrap().recordings.len(), 1);
}

#[test]
fn test_216_custom_says_the_matches_are_attached_in_the_zip_files() {
    let expected = "The following concerned matches are attached in replay_files.zip.";
    assert_eq!(one_ticked("attached").body.lines().nth(2), Some(expected));
}

#[test]
fn test_217_custom_lists_each_match_as_disconnect_abuse_does() {
    let expected = "Match: 42, Date: 2025-10-31, Time: 09:22:09 UTC, Replay: AgeIIDE_Replay_42.aoe2record";
    assert_eq!(one_ticked("listed").body.lines().nth(4), Some(expected));
}

#[test]
fn test_218_custom_is_made_from_fewer_than_5_matches() {
    let held = [ticked(saved("few", "a", &ranked_at(0), &[sync(LONG)]))];
    let reports = folder("few").join("reports");
    let player = (&alice(), &SteamId::Missing);
    let made = make_in_steps(&held, player, Violation::Custom, None, &reports, false, &mut |_, _| {});
    assert!(made.is_ok());
}

#[test]
fn test_219_custom_with_no_ticked_match_of_the_player_says_so() {
    let held = [saved("none", "a", &ranked_at(0), &[sync(LONG)])];
    assert_eq!(custom(&held).unwrap_err(), "no ticked matches with the selected player");
}

#[test]
fn test_220_custom_writes_an_empty_subject_in_report_txt() {
    let made = one_ticked("subject_file").write(&folder("subject_file").join("reports")).unwrap().folder;
    let text = std::fs::read_to_string(made.join("report.txt")).unwrap();
    assert_eq!(text.lines().next(), Some("Subject: "));
}

#[test]
fn test_221_custom_leaves_the_subject_empty() {
    assert_eq!(one_ticked("subject").subject, "");
}

#[test]
fn test_222_elo_deflation_has_its_tooltip() {
    let expected = "Report the ranked matches shorter than 10 minutes that the reported player lost.";
    assert_eq!(Violation::EloDeflation.tooltip(), expected);
}

#[test]
fn test_223_disconnect_abuse_has_its_tooltip() {
    let expected = "Report every ranked match found with no recorded winner in which the reported player played.";
    assert_eq!(Violation::DisconnectAbuse.tooltip(), expected);
}

#[test]
fn test_224_custom_has_its_tooltip() {
    assert_eq!(Violation::Custom.tooltip(), "Report the ticked matches in which the reported player played.");
}
