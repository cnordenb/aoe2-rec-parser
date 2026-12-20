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
fn test_169_a_report_includes_only_recordings_in_which_the_player_played() {
    let held =
        [saved("played", "a", &ranked(), &[sync(SHORT)]), saved("played", "b", &without_alice(), &[sync(SHORT)])];
    assert_eq!(included(&held, Violation::DisconnectAbuse), 1);
}

#[test]
fn test_170_elo_deflation_includes_only_ranked_matches() {
    let held = [short_loss("ranked", "a", &Game::default()), short_loss("ranked", "b", &ranked())];
    assert_eq!(included(&held, Violation::EloDeflation), 1);
}

#[test]
fn test_171_elo_deflation_includes_only_matches_under_ten_minutes() {
    let held = [saved("short", "a", &ranked(), &[sync(LONG), resign(1)]), short_loss("short", "b", &ranked())];
    assert_eq!(included(&held, Violation::EloDeflation), 1);
}

#[test]
fn test_172_elo_deflation_includes_only_matches_the_player_lost() {
    let held = [saved("lost", "a", &ranked(), &[sync(SHORT), resign(2)]), short_loss("lost", "b", &ranked())];
    assert_eq!(included(&held, Violation::EloDeflation), 1);
}

#[test]
fn test_173_disconnect_abuse_includes_only_matches_whose_drop_disconnect_is_yes() {
    let held = [saved("disconnect", "a", &ranked(), &[sync(SHORT)]), short_loss("disconnect", "b", &ranked())];
    assert_eq!(included(&held, Violation::DisconnectAbuse), 1);
}

#[test]
fn test_174_no_violating_match_says_so() {
    let held = [short_loss("none", "a", &ranked())];
    let error = make_report(&held, &alice(), &STEAM, Violation::DisconnectAbuse, None).unwrap_err();
    assert_eq!(error.to_string(), "no violating matches found");
}

#[test]
fn test_175_the_folder_is_named_after_the_name_and_profile_id() {
    assert_eq!(report_of(&[short_loss("named", "a", &ranked())], Violation::EloDeflation).folder, "Alice 1001");
}

#[test]
fn test_176_the_folder_of_a_player_with_no_known_name_is_named_after_the_profile_id() {
    let held = [short_loss("unnamed", "a", &ranked())];
    let player = Selected { name: None, profile_id: Some(1001) };
    assert_eq!(make_report(&held, &player, &STEAM, Violation::EloDeflation, None).unwrap().folder, "1001");
}

#[test]
fn test_177_characters_windows_forbids_in_the_folders_name_become_underscores() {
    let held = [short_loss("forbidden", "a", &ranked())];
    let player = Selected { name: Some(String::from("a?b:c")), profile_id: Some(1001) };
    assert_eq!(make_report(&held, &player, &STEAM, Violation::EloDeflation, None).unwrap().folder, "a_b_c 1001");
}

#[test]
fn test_178_the_folder_holds_report_txt() {
    let made =
        report_of(&[short_loss("txt", "a", &ranked())], Violation::EloDeflation).write(&folder("txt")).unwrap().folder;
    assert!(made.join("report.txt").is_file());
}

#[test]
fn test_179_report_txt_starts_with_the_subject() {
    let text = written(&report_of(&[short_loss("subject", "a", &ranked())], Violation::EloDeflation), "subject");
    assert_eq!(text.lines().next(), Some("Subject: Elo deflation"));
}

#[test]
fn test_180_the_body_names_the_reported_player() {
    let text = written(&report_of(&[short_loss("body", "a", &ranked())], Violation::EloDeflation), "body");
    let expected = "Reporting player Alice (profile ID 1001, Steam ID 76561198016676609).";
    assert_eq!(text.lines().nth(2), Some(expected));
}

#[test]
fn test_181_the_body_has_one_line_for_each_match() {
    let held = [short_loss("lines", "a", &ranked()), short_loss("lines", "b", &ranked())];
    assert_eq!(written(&report_of(&held, Violation::EloDeflation), "lines").lines().skip(3).count(), 2);
}

#[test]
fn test_182_each_matchs_line_is_its_date_and_time_played_in_utc() {
    let held = [short_loss("date", "a", &Game { timestamp: 1_761_902_529, ..ranked() })];
    let text = written(&report_of(&held, Violation::EloDeflation), "date");
    assert_eq!(text.lines().nth(3), Some("2025-10-31 09:22:09 UTC"));
}

#[test]
fn test_183_the_matches_are_listed_oldest_first() {
    let newer = short_loss("order", "a", &Game { timestamp: 2_000_000_000, ..ranked() });
    let older = short_loss("order", "b", &Game { timestamp: 1_000_000_000, ..ranked() });
    let text = written(&report_of(&[newer.clone(), older.clone()], Violation::EloDeflation), "order");
    let lines: Vec<&str> = text.lines().skip(3).collect();
    assert_eq!(lines, vec![older.recording.played_at.to_string(), newer.recording.played_at.to_string()]);
}

#[test]
fn test_184_replay_files_zip_holds_each_recording_included() {
    let held = [short_loss("zip", "a", &ranked()), short_loss("zip", "b", &ranked())];
    let made = report_of(&held, Violation::EloDeflation).write(&folder("zip")).unwrap().folder;
    let expected: Vec<(String, Vec<u8>)> =
        held.iter().map(|held| (held.file.clone(), std::fs::read(&held.path).unwrap())).collect();
    assert_eq!(zip_entries(&std::fs::read(made.join("replay_files.zip")).unwrap()), expected);
}

#[test]
fn test_185_a_report_made_again_replaces_the_earlier_files() {
    let held =
        [saved("again", "a", &ranked(), &[sync(SHORT), resign(1)]), saved("again", "b", &ranked(), &[sync(SHORT)])];
    written(&report_of(&held, Violation::EloDeflation), "again");
    let text = written(&report_of(&held, Violation::DisconnectAbuse), "again");
    assert_eq!(text.lines().next(), Some("Subject: Disconnect abuse"));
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
fn test_186_a_steam_id_not_known_is_left_out() {
    let held = [short_loss("no_steam", "a", &ranked())];
    let report = make_report(&held, &alice(), &SteamId::Missing, Violation::EloDeflation, None).unwrap();
    assert_eq!(written(&report, "no_steam").lines().nth(2), Some("Reporting player Alice (profile ID 1001)."));
}

#[test]
fn test_187_a_name_not_known_is_left_out() {
    let held = [short_loss("no_name", "a", &ranked())];
    let player = Selected { name: None, profile_id: Some(1001) };
    let report = make_report(&held, &player, &STEAM, Violation::EloDeflation, None).unwrap();
    let expected = "Reporting player (profile ID 1001, Steam ID 76561198016676609).";
    assert_eq!(written(&report, "no_name").lines().nth(2), Some(expected));
}

#[test]
fn test_188_disconnect_abuse_tells_of_the_win_streak() {
    let text = disconnects("streak_told", Some(&streak()));
    let told = concat!(
        " They currently have a \"win streak\" of 8 according to ",
        "https://www.ageofempires.com/stats/?profileId=1001&game=age2&matchType=3. ",
        "This \"win streak\" spans at least 2 ranked games with a \"win rate\" of 100%: 8/2."
    );
    assert!(text.lines().nth(2).unwrap().contains(told));
}

#[test]
fn test_189_disconnect_abuse_with_no_win_streak_known_tells_of_none() {
    assert!(!disconnects("streak_none", None).lines().nth(2).unwrap().contains("win streak"));
}

#[test]
fn test_190_disconnect_abuse_ends_its_first_line_with_the_code_of_conduct() {
    let ending = concat!(
        " This blatant disconnect abuse constitutes engaging in behaviour to purposefully undermine matches and ",
        "goes against the spirit of the game. This is counter to World's Edge's code of conduct."
    );
    assert!(disconnects("conduct", Some(&streak())).lines().nth(2).unwrap().ends_with(ending));
}

#[test]
fn test_191_disconnect_abuse_lists_the_disconnects_within_the_win_streak() {
    let expected = concat!(
        "The following 2 matches are disconnects within the span of the \"win streak\". You can find their ",
        "replay files in replay_files.zip."
    );
    assert_eq!(disconnects("within", Some(&streak())).lines().nth(4), Some(expected));
}

#[test]
fn test_192_disconnect_abuse_with_no_win_streak_known_lists_the_disconnects() {
    let expected = "The following 2 matches are disconnects. You can find their replay files in replay_files.zip.";
    assert_eq!(disconnects("without", None).lines().nth(4), Some(expected));
}

#[test]
fn test_193_disconnect_abuse_includes_only_matches_within_the_win_streak() {
    let held = [saved("span", "a", &at(500), &[sync(SHORT)]), saved("span", "b", &at(2_000), &[sync(SHORT)])];
    let report = make_report(&held, &alice(), &STEAM, Violation::DisconnectAbuse, Some(&streak())).unwrap();
    assert_eq!(report.recordings.len(), 1);
}

#[test]
fn test_194_a_disconnects_line_names_its_match_date_time_and_file() {
    let held = [saved("line", "AgeIIDE_Replay_517632583", &at(1_761_902_529), &[sync(SHORT)])];
    let report = make_report(&held, &alice(), &STEAM, Violation::DisconnectAbuse, None).unwrap();
    let expected =
        "Match: 517632583, Date: 2025-10-31, Time: 09:22:09 UTC, Replay: AgeIIDE_Replay_517632583.aoe2record";
    assert_eq!(written(&report, "line").lines().nth(6), Some(expected));
}

#[test]
fn test_195_a_match_id_not_known_is_left_out_of_the_line() {
    let held = [saved("no_id", "a", &at(1_761_902_529), &[sync(SHORT)])];
    let report = make_report(&held, &alice(), &STEAM, Violation::DisconnectAbuse, None).unwrap();
    let expected = "Date: 2025-10-31, Time: 09:22:09 UTC, Replay: a.aoe2record";
    assert_eq!(written(&report, "no_id").lines().nth(6), Some(expected));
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
fn test_196_the_subject_is_the_choice() {
    assert_eq!(report_of(&[short_loss("subject", "a", &ranked())], Violation::EloDeflation).subject, "Elo deflation");
}

#[test]
fn test_197_the_body_starts_with_the_reported_player() {
    let report = report_of(&[short_loss("body", "a", &ranked())], Violation::EloDeflation);
    assert!(report.body.starts_with("Reporting player Alice (profile ID 1001, Steam ID 76561198016676609)."));
}

#[test]
fn test_198_the_zip_files_together_hold_each_recording_included() {
    assert_eq!(zip_in(parts(), "replay_files_1.zip").len() + zip_in(parts(), "replay_files_2.zip").len(), 3);
}

#[test]
fn test_199_no_zip_file_is_larger_than_50_000_000_bytes() {
    let sizes = ["replay_files_1.zip", "replay_files_2.zip"].map(|name| parts().join(name).metadata().unwrap().len());
    assert!(sizes.iter().all(|&size| size <= 50_000_000));
}

#[test]
fn test_200_a_zip_file_takes_recordings_while_they_fit() {
    assert_eq!(zip_in(parts(), "replay_files_1.zip").len(), 2);
}

#[test]
fn test_201_the_recordings_are_put_in_the_zip_files_oldest_first() {
    let names: Vec<String> = zip_in(parts(), "replay_files_2.zip").into_iter().map(|entry| entry.0).collect();
    assert_eq!(names, vec![String::from("m02.aoe2record")]);
}

#[test]
fn test_202_a_report_made_again_removes_the_zip_files_it_no_longer_makes() {
    written_padded("zips_stale");
    let held = disconnects_at("zips_stale", 1);
    let report = make_report(&held, &alice(), &STEAM, Violation::DisconnectAbuse, None).unwrap();
    assert!(!report.write(&folder("zips_stale")).unwrap().folder.join("replay_files_1.zip").exists());
}

#[test]
fn test_203_more_than_5_zip_files_are_warned_of() {
    let expected = "The support form takes at most 5 attachments; this report has 6 zip files.";
    assert_eq!(Written { folder: PathBuf::new(), zips: 6, oversized: Vec::new() }.warning().as_deref(), Some(expected));
}

#[test]
fn test_204_disconnect_abuse_names_each_zip_file() {
    let report = make_report(padded(), &alice(), &STEAM, Violation::DisconnectAbuse, None).unwrap();
    let named = "You can find their replay files in replay_files_1.zip and replay_files_2.zip.";
    assert!(report.body.lines().nth(2).unwrap().ends_with(named));
}
