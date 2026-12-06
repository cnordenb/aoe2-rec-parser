#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::path::PathBuf;

use aoe2_rec_parser::{Held, Report, Selected, SteamId, Violation, load_held, make_report};
use synthetic::{Game, Slot, recording, resign, sync};

const SHORT: u32 = 60_000;
const LONG: u32 = 900_000;

fn folder(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("report").join(name)
}

fn saved(dir: &str, name: &str, game: &Game, operations: &[Vec<u8>]) -> Held {
    let path = folder(dir).join(format!("{name}.aoe2record"));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, recording(game, operations)).unwrap();
    load_held(&path).unwrap()
}

fn ranked() -> Game {
    Game { ranked: 1, ..Game::default() }
}

fn without_alice() -> Game {
    let carol = Slot { profile: 5005, ..Slot::human(1, 2, "Carol") };
    Game { slots: vec![carol, Slot::human(2, 3, "Bob")], ..ranked() }
}

fn alice() -> Selected {
    Selected { name: Some(String::from("Alice")), profile_id: Some(1001) }
}

const STEAM: SteamId = SteamId::Found(76_561_198_016_676_609);

fn report_of(held: &[Held], violation: Violation) -> Report {
    make_report(held, &alice(), &STEAM, violation).unwrap()
}

fn included(held: &[Held], violation: Violation) -> usize {
    make_report(held, &alice(), &STEAM, violation).map_or(0, |report| report.recordings.len())
}

fn short_loss(dir: &str, name: &str, game: &Game) -> Held {
    saved(dir, name, game, &[sync(SHORT), resign(1)])
}

fn written(report: &Report, dir: &str) -> String {
    let made = report.write(&folder(dir)).unwrap();
    std::fs::read_to_string(made.join("report.txt")).unwrap()
}

fn zip_entries(zip: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut entries = Vec::new();
    let mut at = 0;
    let number = |at: usize, len: usize| zip[at..at + len].iter().rev().fold(0, |n, &b| n * 256 + b as usize);
    while at + 30 <= zip.len() && number(at, 4) == 0x0403_4B50 {
        let (size, name_len, extra_len) = (number(at + 18, 4), number(at + 26, 2), number(at + 28, 2));
        let name = String::from_utf8(zip[at + 30..at + 30 + name_len].to_vec()).unwrap();
        let start = at + 30 + name_len + extra_len;
        entries.push((name, zip[start..start + size].to_vec()));
        at = start + size;
    }
    entries
}

#[test]
fn test_129_a_report_includes_only_recordings_in_which_the_player_played() {
    let held =
        [saved("played", "a", &ranked(), &[sync(SHORT)]), saved("played", "b", &without_alice(), &[sync(SHORT)])];
    assert_eq!(included(&held, Violation::DisconnectAbuse), 1);
}

#[test]
fn test_130_elo_deflation_includes_only_ranked_matches() {
    let held = [short_loss("ranked", "a", &Game::default()), short_loss("ranked", "b", &ranked())];
    assert_eq!(included(&held, Violation::EloDeflation), 1);
}

#[test]
fn test_131_elo_deflation_includes_only_matches_under_ten_minutes() {
    let held = [saved("short", "a", &ranked(), &[sync(LONG), resign(1)]), short_loss("short", "b", &ranked())];
    assert_eq!(included(&held, Violation::EloDeflation), 1);
}

#[test]
fn test_132_elo_deflation_includes_only_matches_the_player_lost() {
    let held = [saved("lost", "a", &ranked(), &[sync(SHORT), resign(2)]), short_loss("lost", "b", &ranked())];
    assert_eq!(included(&held, Violation::EloDeflation), 1);
}

#[test]
fn test_133_disconnect_abuse_includes_only_matches_with_no_recorded_winner() {
    let held = [saved("disconnect", "a", &ranked(), &[sync(SHORT)]), short_loss("disconnect", "b", &ranked())];
    assert_eq!(included(&held, Violation::DisconnectAbuse), 1);
}

#[test]
fn test_134_no_violating_match_says_so() {
    let held = [short_loss("none", "a", &ranked())];
    let error = make_report(&held, &alice(), &STEAM, Violation::DisconnectAbuse).unwrap_err();
    assert_eq!(error.to_string(), "no violating matches found");
}

#[test]
fn test_135_the_folder_is_named_after_the_name_and_profile_id() {
    assert_eq!(report_of(&[short_loss("named", "a", &ranked())], Violation::EloDeflation).folder, "Alice 1001");
}

#[test]
fn test_136_the_folder_of_a_player_with_no_known_name_is_named_after_the_profile_id() {
    let held = [short_loss("unnamed", "a", &ranked())];
    let player = Selected { name: None, profile_id: Some(1001) };
    assert_eq!(make_report(&held, &player, &STEAM, Violation::EloDeflation).unwrap().folder, "1001");
}

#[test]
fn test_137_characters_windows_forbids_in_the_folders_name_become_underscores() {
    let held = [short_loss("forbidden", "a", &ranked())];
    let player = Selected { name: Some(String::from("a?b:c")), profile_id: Some(1001) };
    assert_eq!(make_report(&held, &player, &STEAM, Violation::EloDeflation).unwrap().folder, "a_b_c 1001");
}

#[test]
fn test_138_the_folder_holds_report_txt() {
    let made = report_of(&[short_loss("txt", "a", &ranked())], Violation::EloDeflation).write(&folder("txt")).unwrap();
    assert!(made.join("report.txt").is_file());
}

#[test]
fn test_139_report_txt_starts_with_the_subject() {
    let text = written(&report_of(&[short_loss("subject", "a", &ranked())], Violation::EloDeflation), "subject");
    assert_eq!(text.lines().next(), Some("Subject: Elo deflation"));
}

#[test]
fn test_140_the_body_names_the_reported_player() {
    let text = written(&report_of(&[short_loss("body", "a", &ranked())], Violation::EloDeflation), "body");
    let expected = "Reporting player Alice (profile ID 1001, Steam ID 76561198016676609).";
    assert_eq!(text.lines().nth(2), Some(expected));
}

#[test]
fn test_141_the_body_has_one_line_for_each_match() {
    let held = [short_loss("lines", "a", &ranked()), short_loss("lines", "b", &ranked())];
    assert_eq!(written(&report_of(&held, Violation::EloDeflation), "lines").lines().skip(3).count(), 2);
}

#[test]
fn test_142_each_matchs_line_is_its_date_and_time_played_in_utc() {
    let held = [short_loss("date", "a", &Game { timestamp: 1_761_902_529, ..ranked() })];
    let text = written(&report_of(&held, Violation::EloDeflation), "date");
    assert_eq!(text.lines().nth(3), Some("2025-10-31 09:22:09 UTC"));
}

#[test]
fn test_143_the_matches_are_listed_oldest_first() {
    let newer = short_loss("order", "a", &Game { timestamp: 2_000_000_000, ..ranked() });
    let older = short_loss("order", "b", &Game { timestamp: 1_000_000_000, ..ranked() });
    let text = written(&report_of(&[newer.clone(), older.clone()], Violation::EloDeflation), "order");
    let lines: Vec<&str> = text.lines().skip(3).collect();
    assert_eq!(lines, vec![older.recording.played_at.to_string(), newer.recording.played_at.to_string()]);
}

#[test]
fn test_144_replay_files_zip_holds_each_recording_included() {
    let held = [short_loss("zip", "a", &ranked()), short_loss("zip", "b", &ranked())];
    let made = report_of(&held, Violation::EloDeflation).write(&folder("zip")).unwrap();
    let expected: Vec<(String, Vec<u8>)> =
        held.iter().map(|held| (held.file.clone(), std::fs::read(&held.path).unwrap())).collect();
    assert_eq!(zip_entries(&std::fs::read(made.join("replay_files.zip")).unwrap()), expected);
}

#[test]
fn test_145_a_report_made_again_replaces_the_earlier_files() {
    let held =
        [saved("again", "a", &ranked(), &[sync(SHORT), resign(1)]), saved("again", "b", &ranked(), &[sync(SHORT)])];
    written(&report_of(&held, Violation::EloDeflation), "again");
    let text = written(&report_of(&held, Violation::DisconnectAbuse), "again");
    assert_eq!(text.lines().next(), Some("Subject: Disconnect abuse"));
}
