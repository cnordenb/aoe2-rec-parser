#[path = "../fetch/server.rs"]
mod server;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::PathBuf;

use aoe2_rec_parser::{Column, Failure, Held, Request, load_held, status_failure};
use serde_json::{Value, json};
use synthetic::{Game, recording, sync};

fn detail(alice: Option<&str>, bob: Option<&str>) -> Value {
    json!({ "playerList": [{ "userId": "1001", "winLoss": alice }, { "userId": "1002", "winLoss": bob }] })
}

type Answer = Result<Vec<u8>, Failure>;

fn answered(folder: &str, operations: &[Vec<u8>], answer: impl Fn() -> Answer) -> (Held, Vec<Request>) {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("outcome").join(folder);
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("AgeIIDE_Replay_7.aoe2record");
    fs::write(&path, recording(&Game::default(), operations)).unwrap();
    let (mut held, mut asked) = (load_held(&path).unwrap(), Vec::new());
    let verdict = held.query().unwrap().ask(&mut |request| {
        asked.push(request.clone());
        answer()
    });
    held.recording.answer(&verdict.unwrap());
    (held, asked)
}

fn opened(folder: &str, operations: &[Vec<u8>], answer: &Value) -> (Held, Vec<Request>) {
    answered(folder, operations, || Ok(answer.to_string().into_bytes()))
}

fn dropped(folder: &str, answer: impl Fn() -> Answer) -> String {
    Column::DropDisconnect.value(&answered(folder, &[sync(1000)], answer).0.recording, None)
}

fn winner(held: &Held) -> String {
    held.recording.match_rows().into_iter().find(|(label, _)| *label == "Winner").unwrap().1
}

#[test]
fn test_234_winner_shows_the_winner_of_a_result_of_ageofempires_com() {
    assert_eq!(winner(&opened("unrecorded", &[sync(1000)], &detail(Some("Win"), Some("Loss"))).0), "Alice");
}

#[test]
fn test_235_http_204_is_told_apart_as_no_content() {
    assert!(matches!(status_failure(204, None, 0), Some(Failure::NoContent)));
}

#[test]
fn test_236_drop_disconnect_is_no_for_a_match_answered_with_a_result() {
    assert_eq!(dropped("played", || Ok(detail(Some("Win"), Some("Loss")).to_string().into_bytes())), "No");
}
