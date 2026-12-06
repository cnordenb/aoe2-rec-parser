#[path = "server.rs"]
mod server;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use aoe2_rec_parser::{Batch, Collection, FetchError, MAX_HELD, Mode, fetch_streak};
use serde_json::{Value, json};
use server::{PROFILE, Server, downloads, fetched_ids, played};

const NEWEST: (&str, &str) = ("12/5/2026 5:26:47 PM", "2026-12-05T17:26:47.000Z");
const OLDEST: (&str, &str) = ("10/18/2026 6:59:46 AM", "2026-10-18T06:59:46.000Z");
const LOSS: (&str, &str) = ("10/17/2026 9:23:36 AM", "2026-10-17T09:23:36.000Z");

fn result(id: u64, date: &str, win: bool) -> Value {
    json!({ "matchId": id.to_string(), "dateTime": date, "winLoss": if win { "Win" } else { "Loss" } })
}

fn on_streak(streak: u32, lost_within: bool) -> Server {
    let mut matches = vec![
        played(400, "rm_1v1", "2026-12-05T17:30:00.000Z", None),
        played(300, "rm_1v1", NEWEST.1, Some(true)),
        played(200, "rm_1v1", "2026-11-01T10:00:00.000Z", None),
        played(100, "rm_1v1", OLDEST.1, Some(true)),
        played(50, "rm_1v1", LOSS.1, Some(false)),
    ];
    if lost_within {
        matches.insert(3, played(150, "rm_1v1", "2026-10-20T12:00:00.000Z", Some(false)));
    }
    let mut server = Server::with(matches);
    server.streak = streak;
    server.results = vec![result(100, OLDEST.0, true), result(300, NEWEST.0, true), result(50, LOSS.0, false)];
    server
}

fn streak_of(server: &mut Server, folder: &str) -> Result<Batch, FetchError> {
    fetch_streak(PROFILE, &downloads(folder), &mut |request| server.ask(request), &mut |_| {})
}

#[test]
fn test_127_the_win_streak_is_as_long_as_ageofempires_com_says() {
    let batch = streak_of(&mut on_streak(1, false), "streak_length").unwrap();
    assert_eq!(fetched_ids(&batch), vec![300]);
}

#[test]
fn test_128_every_match_from_the_oldest_to_the_newest_win_is_fetched() {
    let batch = streak_of(&mut on_streak(2, false), "streak_span").unwrap();
    assert_eq!(fetched_ids(&batch), vec![100, 200, 300]);
}

#[test]
fn test_129_a_profile_not_on_a_win_streak_is_told_so() {
    let error = streak_of(&mut on_streak(0, false), "no_streak").unwrap_err();
    let expected = "Profile ID 8908806 is currently not on a win streak, so fetching by win streak is unavailable.";
    assert_eq!(error.to_string(), expected);
}

#[test]
fn test_130_a_win_streak_is_held_beyond_the_limit() {
    let batch = streak_of(&mut on_streak(2, false), "streak_limit").unwrap();
    let first = batch.loaded[0].as_ref().unwrap().clone();
    let mut held = Collection::default();
    held.accept((0..MAX_HELD).map(|_| Ok(first.clone())).collect(), Mode::Replace);
    held.take(batch, Mode::Add);
    assert_eq!(held.recordings.len(), MAX_HELD + 3);
}

#[test]
fn test_131_a_match_lost_within_the_win_streak_is_named() {
    let batch = streak_of(&mut on_streak(2, true), "streak_lost").unwrap();
    assert!(batch.warnings.iter().any(|warning| warning.contains("Match 150 ")));
}

#[test]
fn test_132_a_match_lost_within_the_win_streak_asks_for_a_check_on_ageofempires_com() {
    let batch = streak_of(&mut on_streak(2, true), "streak_check").unwrap();
    assert!(batch.warnings.iter().any(|warning| warning.contains("check the win streak on ageofempires.com")));
}

#[test]
fn test_133_a_match_lost_within_the_win_streak_does_not_stop_the_fetch() {
    let batch = streak_of(&mut on_streak(2, true), "streak_still").unwrap();
    assert_eq!(fetched_ids(&batch), vec![100, 150, 200, 300]);
}

#[test]
fn test_134_the_win_streak_read_is_kept_for_its_profile_id() {
    let batch = streak_of(&mut on_streak(2, false), "streak_kept").unwrap();
    let mut held = Collection::default();
    held.take(batch, Mode::Replace);
    assert_eq!(held.streaks[&PROFILE].wins, 2);
}

#[test]
fn test_135_a_win_streak_fetch_says_while_it_reads_the_win_streak() {
    let mut shown = Vec::new();
    let mut server = on_streak(2, false);
    fetch_streak(PROFILE, &downloads("streak_read"), &mut |request| server.ask(request), &mut |progress| {
        shown.push(progress.to_string())
    })
    .unwrap();
    assert_eq!(shown[0], "Reading the win streak...");
}
