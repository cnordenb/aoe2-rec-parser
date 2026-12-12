#[path = "server.rs"]
mod server;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use aoe2_rec_parser::{Batch, Collection, FetchError, MAX_HELD, Mode, fetch_streak};
use server::{PROFILE, Server, downloads, fetched_ids, on_streak, said};

fn streak_of(server: &mut Server, folder: &str) -> Result<Batch, FetchError> {
    fetch_streak(PROFILE, &downloads(folder), &mut |request| server.ask(request), &mut |_| {})
}

#[test]
fn test_160_the_win_streak_is_as_long_as_ageofempires_com_says() {
    let batch = streak_of(&mut on_streak(1, false), "streak_length").unwrap();
    assert_eq!(fetched_ids(&batch), vec![300]);
}

#[test]
fn test_161_every_match_from_the_oldest_to_the_newest_win_is_fetched() {
    let batch = streak_of(&mut on_streak(2, false), "streak_span").unwrap();
    assert_eq!(fetched_ids(&batch), vec![100, 200, 300]);
}

#[test]
fn test_162_a_profile_not_on_a_win_streak_is_told_so() {
    let error = streak_of(&mut on_streak(0, false), "no_streak").unwrap_err();
    let expected = "Profile ID 8908806 is currently not on a win streak, so fetching by win streak is unavailable.";
    assert_eq!(error.to_string(), expected);
}

#[test]
fn test_163_a_win_streak_is_held_beyond_the_limit() {
    let batch = streak_of(&mut on_streak(2, false), "streak_limit").unwrap();
    let first = batch.loaded[0].as_ref().unwrap().clone();
    let mut held = Collection::default();
    held.accept((0..MAX_HELD).map(|_| Ok(first.clone())).collect(), Mode::Replace);
    held.take(batch, Mode::Add);
    assert_eq!(held.recordings.len(), MAX_HELD + 3);
}

#[test]
fn test_164_a_match_lost_within_the_win_streak_is_named() {
    let batch = streak_of(&mut on_streak(2, true), "streak_lost").unwrap();
    assert!(batch.warnings.iter().any(|warning| warning.contains("Match 150 ")));
}

#[test]
fn test_165_a_match_lost_within_the_win_streak_asks_for_a_check_on_ageofempires_com() {
    let batch = streak_of(&mut on_streak(2, true), "streak_check").unwrap();
    assert!(batch.warnings.iter().any(|warning| warning.contains("check the win streak on ageofempires.com")));
}

#[test]
fn test_166_a_match_lost_within_the_win_streak_does_not_stop_the_fetch() {
    let batch = streak_of(&mut on_streak(2, true), "streak_still").unwrap();
    assert_eq!(fetched_ids(&batch), vec![100, 150, 200, 300]);
}

#[test]
fn test_167_the_win_streak_read_is_kept_for_its_profile_id() {
    let batch = streak_of(&mut on_streak(2, false), "streak_kept").unwrap();
    let mut held = Collection::default();
    held.take(batch, Mode::Replace);
    assert_eq!(held.streaks[&PROFILE].wins, 2);
}

#[test]
fn test_168_a_win_streak_fetch_says_while_it_reads_the_win_streak() {
    let mut shown = Vec::new();
    let mut server = on_streak(2, false);
    fetch_streak(PROFILE, &downloads("streak_read"), &mut |request| server.ask(request), &mut |told| {
        shown.push(said(told))
    })
    .unwrap();
    assert_eq!(shown[0], "Reading the win streak...");
}
