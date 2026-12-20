#[path = "server.rs"]
mod server;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use aoe2_rec_parser::{
    AutoRetry, Batch, Collection, Failure, FetchCount, FetchError, FetchKind, Mode, Progress, Request, Stage,
    fetch, retrying, status_failure,
};
use server::{OPPONENT, PROFILE, Server, downloads, listed, said};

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
fn test_055_the_match_list_is_asked_for_the_ranked_1v1_random_map_matches_of_the_profile_id() {
    let mut server = one(1);
    fetched(&mut server, "asked").unwrap();
    let expected =
        "https://data.aoe2companion.com/api/matches?profile_ids=8908806&leaderboard_ids=rm_1v1&page=1&per_page=50";
    assert_eq!(server.asked[0].url, expected);
}

#[test]
fn test_056_another_players_recording_is_fetched_when_the_players_own_is_missing() {
    let mut server = one(1);
    server.saved_by = vec![OPPONENT];
    assert!(fetched(&mut server, "other_copy").unwrap().loaded[0].is_ok());
}

#[test]
fn test_057_a_match_with_no_recording_is_named() {
    let mut server = one(525_737_328);
    server.saved_by = Vec::new();
    let error = fetched(&mut server, "missing").unwrap().loaded.remove(0).unwrap_err();
    assert_eq!(error.to_string(), "match 525737328: no player's recording of it could be fetched");
}

#[test]
fn test_058_fetching_shows_its_progress() {
    assert_eq!(Progress { stage: Stage::Fetching, done: 3, total: 50 }.to_string(), "Fetching 3/50");
}

#[test]
fn test_059_the_number_to_fetch_is_50_when_none_was_saved() {
    assert_eq!(FetchCount::default().get(), 50);
}

#[test]
fn test_060_a_number_typed_below_1_is_set_to_1() {
    assert_eq!(FetchCount::new(0).get(), 1);
}

#[test]
fn test_061_a_number_typed_above_100_is_set_to_100() {
    assert_eq!(FetchCount::new(150).get(), 100);
}

#[test]
fn test_062_the_number_to_fetch_is_read_back_as_it_was_saved() {
    let saved = serde_json::to_string(&FetchCount::new(30)).unwrap();
    assert_eq!(serde_json::from_str::<FetchCount>(&saved).unwrap(), FetchCount::new(30));
}

fn three_with_too_many_at_2() -> Server {
    let mut server = Server::with((1..=3).map(|id| listed(id, "rm_1v1")).collect());
    server.too_many = Some(2);
    server
}

#[test]
fn test_063_too_many_requests_names_the_matches_not_fetched() {
    let batch = fetched(&mut three_with_too_many_at_2(), "too_many_named").unwrap();
    assert!(batch.warnings.iter().any(|warning| warning.contains("Not fetched: 2, 3.")));
}

#[test]
fn test_064_the_profile_ids_player_is_selected_after_a_fetch() {
    let batch = fetched(&mut one(1), "selects").unwrap();
    let mut held = Collection::default();
    held.take(batch, Mode::Replace);
    assert_eq!(held.player.unwrap().profile_id, Some(PROFILE));
}

#[test]
fn test_065_a_fetched_players_name_is_ageofempires_coms() {
    let mut server = one(1);
    server.name = Some(String::from("Hera"));
    assert_eq!(fetched(&mut server, "named").unwrap().selected.unwrap().name.as_deref(), Some("Hera"));
}

#[test]
fn test_066_an_answer_with_http_status_429_is_too_many_requests() {
    assert!(matches!(status_failure(429, None, 0), Some(Failure::TooMany(_))));
}

#[test]
fn test_067_the_profile_ids_player_is_selected_after_a_fetch_that_fails() {
    let error = fetched(&mut Server::with(Vec::new()), "fails_selects").unwrap_err();
    let mut held = Collection::default();
    held.take(Batch::failed(PROFILE, &error), Mode::Replace);
    assert_eq!(held.player.unwrap().profile_id, Some(PROFILE));
}

#[test]
fn test_068_a_fetch_says_while_it_reads_the_match_list() {
    let mut shown = Vec::new();
    let mut server = one(1);
    let wanted = (FetchCount::default(), FetchKind::Ranked1v1);
    fetch(PROFILE, wanted, &downloads("listing"), &mut |request| server.ask(request), &mut |told| {
        shown.push(said(told))
    })
    .unwrap();
    assert_eq!(shown[0], "Reading the match list...");
}

const NOW: u32 = 784_111_677;
const HTTP_DATE: &str = "Sun, 06 Nov 1994 08:49:37 GMT";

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

#[test]
fn test_069_the_retry_checkbox_is_ticked_by_default() {
    assert_eq!(AutoRetry::default(), AutoRetry(true));
}

#[test]
fn test_070_the_wait_lasts_60_seconds_without_retry_after() {
    assert_eq!(waits_for(None), vec![60]);
}

#[test]
fn test_071_the_wait_shows_the_seconds_left() {
    assert_eq!(Progress { stage: Stage::Retrying(12), done: 0, total: 0 }.to_string(), "Retrying in 12 seconds...");
}

#[test]
fn test_072_unticked_a_429_is_not_waited_out() {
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
fn test_073_a_retry_after_date_is_shown_in_the_message() {
    let message = status_failure(429, Some(HTTP_DATE), NOW).unwrap().to_string();
    assert!(message.contains("1994-11-06 08:49:37 UTC"));
}
