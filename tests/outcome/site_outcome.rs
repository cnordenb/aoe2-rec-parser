#[path = "../fetch/server.rs"]
mod server;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::PathBuf;

use aoe2_rec_parser::{
    Column, Failure, FetchCount, FetchKind, Held, Request, averages, fetch, load_decided, shown, status_failure,
};
use serde_json::{Value, json};
use server::{PROFILE, Server, downloads, listed};
use synthetic::{Game, recording, resign, sync};

fn detail(alice: Option<&str>, bob: Option<&str>) -> Value {
    json!({ "playerList": [{ "userId": "1001", "winLoss": alice }, { "userId": "1002", "winLoss": bob }] })
}

type Answer = Result<Vec<u8>, Failure>;

fn answered(folder: &str, operations: &[Vec<u8>], answer: impl Fn() -> Answer) -> (Held, Vec<Request>) {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("outcome").join(folder);
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("AgeIIDE_Replay_7.aoe2record");
    fs::write(&path, recording(&Game::default(), operations)).unwrap();
    let mut asked = Vec::new();
    let held = load_decided(&path, &mut |request| {
        asked.push(request.clone());
        answer()
    });
    (held.unwrap(), asked)
}

fn opened(folder: &str, operations: &[Vec<u8>], answer: &Value) -> (Held, Vec<Request>) {
    answered(folder, operations, || Ok(answer.to_string().into_bytes()))
}

fn dropped(folder: &str, answer: impl Fn() -> Answer) -> String {
    Column::DropDisconnect.value(&answered(folder, &[sync(1000)], answer).0.recording, None)
}

fn alice(held: &Held) -> String {
    shown(held.recording.players[0].outcome)
}

#[test]
fn test_479_a_result_of_ageofempires_com_is_the_players_outcome() {
    assert_eq!(alice(&opened("site", &[sync(1000)], &detail(Some("Win"), Some("Loss"))).0), "Won");
}

#[test]
fn test_480_resignations_decide_when_ageofempires_com_gives_no_result() {
    assert_eq!(alice(&opened("resigned", &[sync(1000), resign(1)], &detail(None, None)).0), "Lost");
}

#[test]
fn test_481_the_result_asked_for_a_recording_fetched_is_that_of_the_match_fetched() {
    let mut server = Server::with(vec![listed(42, "rm_1v1")]);
    let wanted = (FetchCount::default(), FetchKind::Ranked1v1);
    fetch(PROFILE, wanted, &downloads("outcome_fetched"), &mut |request| server.ask(request), &mut |_| {}).unwrap();
    let details = server.asked.iter().filter(|request| request.url.ends_with("GetMatchDetail"));
    let bodies = details.filter_map(|request| request.body.as_ref());
    assert_eq!(bodies.filter(|body| body.contains("\"matchId\":42")).count(), 1);
}

#[test]
fn test_482_the_result_asked_for_a_file_named_as_a_replay_is_that_of_its_number() {
    let asked = opened("named", &[sync(1000)], &detail(None, None)).1;
    assert!(asked[0].body.as_ref().unwrap().contains("\"matchId\":7"));
}

#[test]
fn test_483_a_result_of_ageofempires_com_is_no_recorded_winner() {
    assert!(!opened("unrecorded", &[sync(1000)], &detail(Some("Win"), Some("Loss"))).0.recording.has_winner());
}

#[test]
fn test_484_a_win_rate_leaves_out_a_result_of_ageofempires_com_alone() {
    let by_site = opened("rate_site", &[sync(60_000)], &detail(Some("Win"), Some("Loss"))).0.recording;
    let resigned = opened("rate_recorded", &[sync(60_000), resign(1)], &detail(None, None)).0.recording;
    assert_eq!(averages(&[by_site, resigned], &[]).unwrap().chosen[0].win_rate, Some(0.0));
}

#[test]
fn test_485_http_204_is_told_apart_as_no_content() {
    assert!(matches!(status_failure(204, None, 0), Some(Failure::NoContent)));
}

#[test]
fn test_486_drop_disconnect_is_yes_for_a_match_answered_with_no_content() {
    assert_eq!(dropped("dropped", || Err(Failure::NoContent)), "Yes");
}

#[test]
fn test_487_drop_disconnect_is_no_for_a_match_answered_with_a_result() {
    assert_eq!(dropped("played", || Ok(detail(Some("Win"), Some("Loss")).to_string().into_bytes())), "No");
}

#[test]
fn test_488_drop_disconnect_is_n_a_for_a_match_answered_with_null() {
    assert_eq!(dropped("null", || Ok(b"null".to_vec())), "N/A");
}

#[test]
fn test_489_drop_disconnect_is_n_a_for_a_match_with_no_answer() {
    assert_eq!(dropped("unanswered", || Err(Failure::Other(String::from("no network")))), "N/A");
}
