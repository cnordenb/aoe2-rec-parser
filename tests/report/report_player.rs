#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::path::PathBuf;
use std::sync::OnceLock;

use aoe2_rec_parser::{Held, PlayedAt, Report, Selected, SteamId, Streak, Violation, Written, load_held, make_report};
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
    answered(load_held(&path).unwrap(), true)
}

fn answered(mut held: Held, dropped: bool) -> Held {
    held.recording.dropped = Some(dropped);
    held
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
    make_report(held, &alice(), &STEAM, violation, None).unwrap()
}

fn included(held: &[Held], violation: Violation) -> usize {
    make_report(held, &alice(), &STEAM, violation, None).map_or(0, |report| report.recordings.len())
}

fn short_loss(dir: &str, name: &str, game: &Game) -> Held {
    answered(saved(dir, name, game, &[sync(SHORT), resign(1)]), false)
}

fn written(report: &Report, dir: &str) -> String {
    let made = report.write(&folder(dir)).unwrap().folder;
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
fn test_079_a_report_includes_only_recordings_in_which_the_player_played() {
    let held =
        [saved("played", "a", &ranked(), &[sync(SHORT)]), saved("played", "b", &without_alice(), &[sync(SHORT)])];
    assert_eq!(included(&held, Violation::DisconnectAbuse), 1);
}

#[test]
fn test_080_elo_deflation_includes_only_matches_under_ten_minutes() {
    let held = [saved("short", "a", &ranked(), &[sync(LONG), resign(1)]), short_loss("short", "b", &ranked())];
    assert_eq!(included(&held, Violation::EloDeflation), 1);
}

#[test]
fn test_081_no_violating_match_says_so() {
    let held = [short_loss("none", "a", &ranked())];
    let error = make_report(&held, &alice(), &STEAM, Violation::DisconnectAbuse, None).unwrap_err();
    assert_eq!(error.to_string(), "no violating matches found");
}

#[test]
fn test_082_characters_windows_forbids_in_the_folders_name_become_underscores() {
    let held = [short_loss("forbidden", "a", &ranked())];
    let player = Selected { name: Some(String::from("a?b:c")), profile_id: Some(1001) };
    assert_eq!(make_report(&held, &player, &STEAM, Violation::EloDeflation, None).unwrap().folder, "a_b_c 1001");
}

#[test]
fn test_083_the_matches_are_listed_oldest_first() {
    let newer = short_loss("order", "a", &Game { timestamp: 2_000_000_000, ..ranked() });
    let older = short_loss("order", "b", &Game { timestamp: 1_000_000_000, ..ranked() });
    let text = written(&report_of(&[newer.clone(), older.clone()], Violation::EloDeflation), "order");
    let lines: Vec<&str> = text.lines().skip(3).collect();
    assert_eq!(lines, vec![older.recording.played_at.to_string(), newer.recording.played_at.to_string()]);
}

#[test]
fn test_084_replay_files_zip_holds_each_recording_included() {
    let held = [short_loss("zip", "a", &ranked()), short_loss("zip", "b", &ranked())];
    let made = report_of(&held, Violation::EloDeflation).write(&folder("zip")).unwrap().folder;
    let expected: Vec<(String, Vec<u8>)> =
        held.iter().map(|held| (held.file.clone(), std::fs::read(&held.path).unwrap())).collect();
    assert_eq!(zip_entries(&std::fs::read(made.join("replay_files.zip")).unwrap()), expected);
}

fn streak() -> Streak {
    Streak { wins: 8, from: PlayedAt::from_unix(1_000), to: PlayedAt::from_unix(3_000) }
}

fn at(time: u32) -> Game {
    Game { timestamp: time, ..ranked() }
}

fn disconnects(dir: &str, streak: Option<&Streak>) -> String {
    let held = [saved(dir, "a", &at(2_000), &[sync(SHORT)]), saved(dir, "b", &at(2_500), &[sync(SHORT)])];
    let report = make_report(&held, &alice(), &STEAM, Violation::DisconnectAbuse, streak).unwrap();
    written(&report, dir)
}

#[test]
fn test_085_disconnect_abuse_tells_of_the_win_streak() {
    let text = disconnects("streak_told", Some(&streak()));
    let told = concat!(
        " They currently have a \"win streak\" of 8 according to ",
        "https://www.ageofempires.com/stats/?profileId=1001&game=age2&matchType=3. ",
        "This \"win streak\" spans at least 2 ranked games with a \"win rate\" of 100%: 8/2."
    );
    assert!(text.lines().nth(2).unwrap().contains(told));
}

#[test]
fn test_086_disconnect_abuse_lists_the_disconnects_within_the_win_streak() {
    let expected = concat!(
        "The following 2 matches are disconnects within the span of the \"win streak\". You can find their ",
        "replay files in replay_files.zip."
    );
    assert_eq!(disconnects("within", Some(&streak())).lines().nth(4), Some(expected));
}

#[test]
fn test_087_disconnect_abuse_with_no_win_streak_known_lists_the_disconnects() {
    let expected = "The following 2 matches are disconnects. You can find their replay files in replay_files.zip.";
    assert_eq!(disconnects("without", None).lines().nth(4), Some(expected));
}

fn disconnects_at(dir: &str, count: u32) -> Vec<Held> {
    (0..count).map(|n| saved(dir, &format!("m{n:02}"), &at(1_000 + n), &[sync(SHORT)])).collect()
}

const PADDED: u64 = 17_000_000;

fn padded() -> &'static [Held] {
    static PADDED_HELD: OnceLock<Vec<Held>> = OnceLock::new();
    PADDED_HELD.get_or_init(|| {
        let held = disconnects_at("padded", 3);
        held.iter()
            .for_each(|held| std::fs::File::options().write(true).open(&held.path).unwrap().set_len(PADDED).unwrap());
        held
    })
}

fn written_padded(dir: &str) -> Written {
    make_report(padded(), &alice(), &STEAM, Violation::DisconnectAbuse, None).unwrap().write(&folder(dir)).unwrap()
}

fn parts() -> &'static PathBuf {
    static PARTS: OnceLock<PathBuf> = OnceLock::new();
    PARTS.get_or_init(|| written_padded("parts").folder)
}

fn zip_in(made: &std::path::Path, name: &str) -> Vec<(String, Vec<u8>)> {
    zip_entries(&std::fs::read(made.join(name)).unwrap())
}

#[test]
fn test_088_the_body_starts_with_the_reported_player() {
    let report = report_of(&[short_loss("body", "a", &ranked())], Violation::EloDeflation);
    assert!(report.body.starts_with("Reporting player Alice (profile ID 1001, Steam ID 76561198016676609)."));
}

#[test]
fn test_089_the_recordings_are_put_in_the_zip_files_oldest_first() {
    let names: Vec<String> = zip_in(parts(), "replay_files_2.zip").into_iter().map(|entry| entry.0).collect();
    assert_eq!(names, vec![String::from("m02.aoe2record")]);
}

#[test]
fn test_090_a_report_made_again_removes_the_zip_files_it_no_longer_makes() {
    written_padded("zips_stale");
    let held = disconnects_at("zips_stale", 1);
    let report = make_report(&held, &alice(), &STEAM, Violation::DisconnectAbuse, None).unwrap();
    assert!(!report.write(&folder("zips_stale")).unwrap().folder.join("replay_files_1.zip").exists());
}

#[test]
fn test_091_more_than_5_zip_files_are_warned_of() {
    let expected = "The support form takes at most 5 attachments; this report has 6 zip files.";
    assert_eq!(Written { folder: PathBuf::new(), zips: 6, oversized: Vec::new() }.warning().as_deref(), Some(expected));
}

#[test]
fn test_092_disconnect_abuse_names_each_zip_file() {
    let report = make_report(padded(), &alice(), &STEAM, Violation::DisconnectAbuse, None).unwrap();
    let named = "You can find their replay files in replay_files_1.zip and replay_files_2.zip.";
    assert!(report.body.lines().nth(2).unwrap().ends_with(named));
}
