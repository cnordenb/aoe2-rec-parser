#[path = "server.rs"]
mod server;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use aoe2_rec_parser::{
    AutoRetry, Batch, Collection, Failure, FetchCount, FetchError, FetchKind, Mode, Progress, Request, Stage, SteamId,
    fetch, player_card, retrying, status_failure,
};
use server::{OPPONENT, PROFILE, Server, downloads, fetched_ids, listed};

fn fetch_with(server: &mut Server, count: FetchCount, folder: &str) -> Result<Batch, FetchError> {
    let wanted = (count, FetchKind::Ranked1v1);
    fetch(PROFILE, wanted, &downloads(folder), &mut |request| server.ask(request), &mut |_| {})
}

fn fetched(server: &mut Server, folder: &str) -> Result<Batch, FetchError> {
    fetch_with(server, FetchCount::default(), folder)
}

fn one(id: u64) -> Server {
    Server::with(vec![listed(id, "rm_1v1")])
}

#[test]
fn test_120_the_match_list_is_asked_for_the_ranked_1v1_random_map_matches_of_the_profile_id() {
    let mut server = one(1);
    fetched(&mut server, "asked").unwrap();
    let expected =
        "https://data.aoe2companion.com/api/matches?profile_ids=8908806&leaderboard_ids=rm_1v1&page=1&per_page=50";
    assert_eq!(server.asked[0].url, expected);
}

#[test]
fn test_121_as_many_matches_as_the_number_to_fetch_are_fetched() {
    let mut server = Server::with((1..=60).map(|id| listed(id, "rm_1v1")).collect());
    assert_eq!(fetch_with(&mut server, FetchCount::new(30), "latest").unwrap().loaded.len(), 30);
}

#[test]
fn test_122_matches_of_other_leaderboards_are_left_out() {
    let mut server = Server::with(vec![listed(1, "ew_1v1"), listed(2, "rm_1v1"), listed(3, "dm_1v1")]);
    assert_eq!(fetched(&mut server, "leaderboards").unwrap().loaded.len(), 1);
}

#[test]
fn test_123_matches_with_no_recorded_winner_are_fetched() {
    let batch = fetched(&mut one(1), "no_winner").unwrap();
    assert!(!batch.loaded[0].as_ref().unwrap().recording.has_winner());
}

#[test]
fn test_124_another_players_recording_is_fetched_when_the_players_own_is_missing() {
    let mut server = one(1);
    server.saved_by = vec![OPPONENT];
    assert!(fetched(&mut server, "other_copy").unwrap().loaded[0].is_ok());
}

#[test]
fn test_125_a_match_with_no_recording_is_named() {
    let mut server = one(525_737_328);
    server.saved_by = Vec::new();
    let error = fetched(&mut server, "missing").unwrap().loaded.remove(0).unwrap_err();
    assert_eq!(error.to_string(), "match 525737328: no player's recording of it could be fetched");
}

#[test]
fn test_126_fetching_shows_its_progress() {
    assert_eq!(Progress { stage: Stage::Fetching, done: 3, total: 50 }.to_string(), "Fetching 3/50");
}

#[test]
fn test_127_an_unreadable_match_list_says_why() {
    let mut server = one(1);
    server.list = Err(String::from("timed out"));
    assert_eq!(fetched(&mut server, "unreadable").unwrap_err().to_string(), "Could not read the match list: timed out");
}

#[test]
fn test_128_an_empty_match_list_says_so() {
    let error = fetched(&mut Server::with(Vec::new()), "empty").unwrap_err();
    assert_eq!(error.to_string(), "Profile ID 8908806 has no ranked 1v1 Random Map matches.");
}

#[test]
fn test_129_each_recording_fetched_is_saved_in_the_downloads_folder() {
    fetched(&mut one(7), "saved").unwrap();
    assert!(downloads("saved").join("AgeIIDE_Replay_7.aoe2record").is_file());
}

#[test]
fn test_130_the_number_to_fetch_is_50_when_none_was_saved() {
    assert_eq!(FetchCount::default().get(), 50);
}

#[test]
fn test_131_the_number_to_fetch_is_at_least_1() {
    assert_eq!(FetchCount::new(1).lower().get(), 1);
}

#[test]
fn test_132_the_number_to_fetch_is_at_most_100() {
    assert_eq!(FetchCount::new(100).raise().get(), 100);
}

#[test]
fn test_133_a_number_typed_below_1_is_set_to_1() {
    assert_eq!(FetchCount::new(0).get(), 1);
}

#[test]
fn test_134_a_number_typed_above_100_is_set_to_100() {
    assert_eq!(FetchCount::new(150).get(), 100);
}

#[test]
fn test_135_plus_raises_the_number_to_fetch_by_1() {
    assert_eq!(FetchCount::new(50).raise().get(), 51);
}

#[test]
fn test_136_minus_lowers_the_number_to_fetch_by_1() {
    assert_eq!(FetchCount::new(50).lower().get(), 49);
}

#[test]
fn test_137_the_number_to_fetch_is_read_back_as_it_was_saved() {
    let saved = serde_json::to_string(&FetchCount::new(30)).unwrap();
    assert_eq!(serde_json::from_str::<FetchCount>(&saved).unwrap(), FetchCount::new(30));
}

fn three_with_too_many_at_2() -> Server {
    let mut server = Server::with((1..=3).map(|id| listed(id, "rm_1v1")).collect());
    server.too_many = Some(2);
    server
}

#[test]
fn test_138_too_many_requests_stops_the_fetch() {
    let mut server = three_with_too_many_at_2();
    fetched(&mut server, "too_many_stop").unwrap();
    assert!(!server.asked.iter().any(|request| request.url.contains("gameId=3&")));
}

#[test]
fn test_139_too_many_requests_says_so() {
    let batch = fetched(&mut three_with_too_many_at_2(), "too_many_says").unwrap();
    assert!(batch.warnings.iter().any(|warning| warning.contains("the server received too many requests")));
}

#[test]
fn test_140_the_recordings_fetched_before_too_many_requests_are_kept() {
    let batch = fetched(&mut three_with_too_many_at_2(), "too_many_kept").unwrap();
    assert_eq!(fetched_ids(&batch), vec![1]);
}

#[test]
fn test_141_too_many_requests_names_the_matches_not_fetched() {
    let batch = fetched(&mut three_with_too_many_at_2(), "too_many_named").unwrap();
    assert!(batch.warnings.iter().any(|warning| warning.contains("Not fetched: 2, 3.")));
}

#[test]
fn test_142_the_profile_ids_player_is_selected_after_a_fetch() {
    let batch = fetched(&mut one(1), "selects").unwrap();
    let mut held = Collection::default();
    held.take(batch, Mode::Replace);
    assert_eq!(held.player.unwrap().profile_id, Some(PROFILE));
}

#[test]
fn test_143_a_fetched_players_name_is_ageofempires_coms() {
    let mut server = one(1);
    server.name = Some(String::from("Hera"));
    assert_eq!(fetched(&mut server, "named").unwrap().selected.unwrap().name.as_deref(), Some("Hera"));
}

#[test]
fn test_144_a_fetched_player_with_no_name_on_ageofempires_com_is_shown_as_n_a() {
    let selected = fetched(&mut one(1), "unnamed").unwrap().selected.unwrap();
    assert_eq!(player_card(Some(&selected), &SteamId::Missing)[0], ("Name", String::from("N/A")));
}

#[test]
fn test_145_an_answer_with_http_status_429_is_too_many_requests() {
    assert!(matches!(status_failure(429, None, 0), Some(Failure::TooMany(_))));
}

#[test]
fn test_146_the_profile_ids_player_is_selected_after_a_fetch_that_fails() {
    let error = fetched(&mut Server::with(Vec::new()), "fails_selects").unwrap_err();
    let mut held = Collection::default();
    held.take(Batch::failed(PROFILE, &error), Mode::Replace);
    assert_eq!(held.player.unwrap().profile_id, Some(PROFILE));
}

#[test]
fn test_147_a_fetch_says_while_it_reads_the_match_list() {
    let mut shown = Vec::new();
    let mut server = one(1);
    let wanted = (FetchCount::default(), FetchKind::Ranked1v1);
    fetch(PROFILE, wanted, &downloads("listing"), &mut |request| server.ask(request), &mut |progress| {
        shown.push(progress.to_string())
    })
    .unwrap();
    assert_eq!(shown[0], "Reading the match list...");
}

const NOW: u32 = 784_111_677;
const HTTP_DATE: &str = "Sun, 06 Nov 1994 08:49:37 GMT";

fn fetched_retrying(server: &mut Server, folder: &str, waits: &mut Vec<u64>, go_on: bool) -> Batch {
    let mut ask = retrying(
        AutoRetry(true),
        |request: &Request| server.ask(request),
        |seconds| {
            waits.push(seconds);
            go_on
        },
    );
    let wanted = (FetchCount::default(), FetchKind::Ranked1v1);
    fetch(PROFILE, wanted, &downloads(folder), &mut ask, &mut |_| {}).unwrap()
}

fn waits_for(header: Option<&str>) -> Vec<u64> {
    let (mut waits, mut answers) = (Vec::new(), vec![Ok(Vec::new()), Err(status_failure(429, header, NOW).unwrap())]);
    retrying(
        AutoRetry(true),
        |_: &Request| answers.pop().unwrap(),
        |seconds| {
            waits.push(seconds);
            true
        },
    )(&Request::get(String::new()))
    .unwrap();
    waits
}

fn too_many_at_2_times(times: usize) -> Server {
    let mut server = three_with_too_many_at_2();
    server.too_many_left = times;
    server
}

#[test]
fn test_148_the_retry_checkbox_is_ticked_by_default() {
    assert_eq!(AutoRetry::default(), AutoRetry(true));
}

#[test]
fn test_149_a_recording_answered_with_429_is_asked_for_again_after_the_wait() {
    let batch = fetched_retrying(&mut too_many_at_2_times(1), "retry_recording", &mut Vec::new(), true);
    assert_eq!(fetched_ids(&batch), vec![1, 2, 3]);
}

#[test]
fn test_150_the_match_list_answered_with_429_is_asked_for_again_after_the_wait() {
    let mut server = one(1);
    server.list_too_many = 1;
    assert_eq!(fetched_ids(&fetched_retrying(&mut server, "retry_list", &mut Vec::new(), true)), vec![1]);
}

#[test]
fn test_151_the_wait_lasts_the_seconds_of_retry_after() {
    assert_eq!(waits_for(Some("120")), vec![120]);
}

#[test]
fn test_152_the_wait_lasts_until_the_date_of_retry_after() {
    assert_eq!(waits_for(Some(HTTP_DATE)), vec![100]);
}

#[test]
fn test_153_the_wait_lasts_60_seconds_without_retry_after() {
    assert_eq!(waits_for(None), vec![60]);
}

#[test]
fn test_154_the_wait_shows_the_seconds_left() {
    assert_eq!(Progress { stage: Stage::Retrying(12), done: 0, total: 0 }.to_string(), "Retrying in 12 seconds...");
}

#[test]
fn test_155_a_fetch_cancelled_in_its_wait_keeps_the_recordings_fetched() {
    let batch = fetched_retrying(&mut too_many_at_2_times(1), "retry_cancelled", &mut Vec::new(), false);
    assert_eq!(fetched_ids(&batch), vec![1]);
}

#[test]
fn test_156_a_429_again_after_the_wait_stops_the_fetch() {
    let mut server = too_many_at_2_times(2);
    fetched_retrying(&mut server, "retry_stops", &mut Vec::new(), true);
    assert!(!server.asked.iter().any(|request| request.url.contains("gameId=3&")));
}

#[test]
fn test_157_unticked_a_429_is_not_waited_out() {
    let mut waits = Vec::new();
    let answer = retrying(
        AutoRetry(false),
        |_: &Request| Err(Failure::TooMany(None)),
        |seconds| {
            waits.push(seconds);
            true
        },
    )(&Request::get(String::new()));
    assert!(matches!(answer, Err(Failure::TooMany(None))) && waits.is_empty());
}

#[test]
fn test_158_a_retry_after_date_is_shown_in_the_message() {
    let message = status_failure(429, Some(HTTP_DATE), NOW).unwrap().to_string();
    assert!(message.contains("1994-11-06 08:49:37 UTC"));
}

#[test]
fn test_159_the_end_of_a_retry_after_of_seconds_is_shown_in_the_message() {
    assert!(status_failure(429, Some("100"), NOW).unwrap().to_string().contains("1994-11-06 08:49:37 UTC"));
}
