#[path = "server.rs"]
mod server;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use aoe2_rec_parser::{
    Batch, Collection, FetchCount, FetchError, Mode, Progress, Stage, SteamId, fetch, player_card, status_failure,
};
use server::{OPPONENT, PROFILE, Server, downloads, fetched_ids, listed};

fn fetch_with(server: &mut Server, count: FetchCount, folder: &str) -> Result<Batch, FetchError> {
    fetch(PROFILE, count, &downloads(folder), &mut |request| server.ask(request), &mut |_| {})
}

fn fetched(server: &mut Server, folder: &str) -> Result<Batch, FetchError> {
    fetch_with(server, FetchCount::default(), folder)
}

fn one(id: u64) -> Server {
    Server::with(vec![listed(id, "rm_1v1")])
}

#[test]
fn test_099_the_match_list_is_asked_for_the_ranked_1v1_random_map_matches_of_the_profile_id() {
    let mut server = one(1);
    fetched(&mut server, "asked").unwrap();
    let expected =
        "https://data.aoe2companion.com/api/matches?profile_ids=8908806&leaderboard_ids=rm_1v1&page=1&per_page=50";
    assert_eq!(server.asked[0].url, expected);
}

#[test]
fn test_100_as_many_matches_as_the_number_to_fetch_are_fetched() {
    let mut server = Server::with((1..=60).map(|id| listed(id, "rm_1v1")).collect());
    assert_eq!(fetch_with(&mut server, FetchCount::new(30), "latest").unwrap().loaded.len(), 30);
}

#[test]
fn test_101_matches_of_other_leaderboards_are_left_out() {
    let mut server = Server::with(vec![listed(1, "ew_1v1"), listed(2, "rm_1v1"), listed(3, "dm_1v1")]);
    assert_eq!(fetched(&mut server, "leaderboards").unwrap().loaded.len(), 1);
}

#[test]
fn test_102_matches_with_no_recorded_winner_are_fetched() {
    let batch = fetched(&mut one(1), "no_winner").unwrap();
    assert!(!batch.loaded[0].as_ref().unwrap().recording.has_winner());
}

#[test]
fn test_103_another_players_recording_is_fetched_when_the_players_own_is_missing() {
    let mut server = one(1);
    server.saved_by = vec![OPPONENT];
    assert!(fetched(&mut server, "other_copy").unwrap().loaded[0].is_ok());
}

#[test]
fn test_104_a_match_with_no_recording_is_named() {
    let mut server = one(525_737_328);
    server.saved_by = Vec::new();
    let error = fetched(&mut server, "missing").unwrap().loaded.remove(0).unwrap_err();
    assert_eq!(error.to_string(), "match 525737328: no player's recording of it could be fetched");
}

#[test]
fn test_105_fetching_shows_its_progress() {
    assert_eq!(Progress { stage: Stage::Fetching, done: 3, total: 50 }.to_string(), "Fetching 3/50");
}

#[test]
fn test_106_an_unreadable_match_list_says_why() {
    let mut server = one(1);
    server.list = Err(String::from("timed out"));
    assert_eq!(fetched(&mut server, "unreadable").unwrap_err().to_string(), "Could not read the match list: timed out");
}

#[test]
fn test_107_an_empty_match_list_says_so() {
    let error = fetched(&mut Server::with(Vec::new()), "empty").unwrap_err();
    assert_eq!(error.to_string(), "Profile ID 8908806 has no ranked 1v1 Random Map matches.");
}

#[test]
fn test_108_each_recording_fetched_is_saved_in_the_downloads_folder() {
    fetched(&mut one(7), "saved").unwrap();
    assert!(downloads("saved").join("AgeIIDE_Replay_7.aoe2record").is_file());
}

#[test]
fn test_109_the_number_to_fetch_is_50_when_none_was_saved() {
    assert_eq!(FetchCount::default().get(), 50);
}

#[test]
fn test_110_the_number_to_fetch_is_at_least_1() {
    assert_eq!(FetchCount::new(1).lower().get(), 1);
}

#[test]
fn test_111_the_number_to_fetch_is_at_most_100() {
    assert_eq!(FetchCount::new(100).raise().get(), 100);
}

#[test]
fn test_112_a_number_typed_below_1_is_set_to_1() {
    assert_eq!(FetchCount::new(0).get(), 1);
}

#[test]
fn test_113_a_number_typed_above_100_is_set_to_100() {
    assert_eq!(FetchCount::new(150).get(), 100);
}

#[test]
fn test_114_plus_raises_the_number_to_fetch_by_1() {
    assert_eq!(FetchCount::new(50).raise().get(), 51);
}

#[test]
fn test_115_minus_lowers_the_number_to_fetch_by_1() {
    assert_eq!(FetchCount::new(50).lower().get(), 49);
}

#[test]
fn test_116_the_number_to_fetch_is_read_back_as_it_was_saved() {
    let saved = serde_json::to_string(&FetchCount::new(30)).unwrap();
    assert_eq!(serde_json::from_str::<FetchCount>(&saved).unwrap(), FetchCount::new(30));
}

fn three_with_too_many_at_2() -> Server {
    let mut server = Server::with((1..=3).map(|id| listed(id, "rm_1v1")).collect());
    server.too_many = Some(2);
    server
}

#[test]
fn test_117_too_many_requests_stops_the_fetch() {
    let mut server = three_with_too_many_at_2();
    fetched(&mut server, "too_many_stop").unwrap();
    assert!(!server.asked.iter().any(|request| request.url.contains("gameId=3&")));
}

#[test]
fn test_118_too_many_requests_says_so() {
    let batch = fetched(&mut three_with_too_many_at_2(), "too_many_says").unwrap();
    assert!(batch.warnings.iter().any(|warning| warning.contains("the server received too many requests")));
}

#[test]
fn test_119_the_recordings_fetched_before_too_many_requests_are_kept() {
    let batch = fetched(&mut three_with_too_many_at_2(), "too_many_kept").unwrap();
    assert_eq!(fetched_ids(&batch), vec![1]);
}

#[test]
fn test_120_too_many_requests_names_the_matches_not_fetched() {
    let batch = fetched(&mut three_with_too_many_at_2(), "too_many_named").unwrap();
    assert!(batch.warnings.iter().any(|warning| warning.contains("Not fetched: 2, 3.")));
}

#[test]
fn test_121_the_profile_ids_player_is_selected_after_a_fetch() {
    let batch = fetched(&mut one(1), "selects").unwrap();
    let mut held = Collection::default();
    held.take(batch, Mode::Replace);
    assert_eq!(held.player.unwrap().profile_id, Some(PROFILE));
}

#[test]
fn test_122_a_fetched_players_name_is_ageofempires_coms() {
    let mut server = one(1);
    server.name = Some(String::from("Hera"));
    assert_eq!(fetched(&mut server, "named").unwrap().selected.unwrap().name.as_deref(), Some("Hera"));
}

#[test]
fn test_123_a_fetched_player_with_no_name_on_ageofempires_com_is_shown_as_n_a() {
    let selected = fetched(&mut one(1), "unnamed").unwrap().selected.unwrap();
    assert_eq!(player_card(Some(&selected), &SteamId::Missing)[0], ("Name", String::from("N/A")));
}

#[test]
fn test_124_an_answer_with_http_status_429_is_too_many_requests() {
    assert!(matches!(status_failure(429), Some(aoe2_rec_parser::Failure::TooMany)));
}

#[test]
fn test_125_the_profile_ids_player_is_selected_after_a_fetch_that_fails() {
    let error = fetched(&mut Server::with(Vec::new()), "fails_selects").unwrap_err();
    let mut held = Collection::default();
    held.take(Batch::failed(PROFILE, &error), Mode::Replace);
    assert_eq!(held.player.unwrap().profile_id, Some(PROFILE));
}

#[test]
fn test_126_a_fetch_says_while_it_reads_the_match_list() {
    let mut shown = Vec::new();
    let mut server = one(1);
    fetch(PROFILE, FetchCount::default(), &downloads("listing"), &mut |request| server.ask(request), &mut |progress| {
        shown.push(progress.to_string())
    })
    .unwrap();
    assert_eq!(shown[0], "Reading the match list...");
}
