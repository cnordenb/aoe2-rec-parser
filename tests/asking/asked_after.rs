#[path = "../gui/driver.rs"]
mod driver;
#[path = "replays.rs"]
mod replays;
#[path = "../fetch/server.rs"]
mod server;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use aoe2_rec_parser::gui::dialogs::options::Options;
use aoe2_rec_parser::{
    Asks, Collection, Column, Failure, FetchCount, FetchKind, Held, Mode, Progress, Query, Stage, Told, fetch,
    fetch_match_data, load_held, recordings_csv,
};
use driver::Driver;
use replays::saved;
use server::{PROFILE, Server, downloads, listed};
use synthetic::{Game, resign, sync};

static ANSWER: AtomicBool = AtomicBool::new(false);

fn held_back() -> Asks {
    Box::new(|_| {
        while !ANSWER.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(5));
        }
        Err(Failure::NoContent)
    })
}

fn ranked() -> Game {
    Game { ranked: 1, ..Game::default() }
}

fn replay(dir: &str, operations: &[Vec<u8>]) -> Held {
    load_held(&saved(dir, "AgeIIDE_Replay_7.aoe2record", &ranked(), operations)).unwrap()
}

fn awaited(dir: &str) -> Held {
    let mut held = replay(dir, &[sync(1000)]);
    held.await_site();
    held
}

fn checked(dir: &str, dropped: Option<bool>, operations: &[Vec<u8>]) -> Collection {
    let (mut held, mut list) = (replay(dir, operations), Collection::default());
    held.recording.dropped = dropped;
    list.accept(vec![Ok(held)], Mode::Replace);
    list.check_drops();
    list
}

fn queries(count: u64) -> Vec<Query> {
    (1..=count).map(|id| Query { path: PathBuf::from(id.to_string()), id, profile: 1001 }).collect()
}

#[test]
fn test_267_drop_disconnect_shows_the_answer_once_ageofempires_com_has_answered() {
    let mut driver = Driver::on(Options { match_data: true, ..Options::default() }, held_back, |_| {});
    driver.drop_files(&[saved("answered", "AgeIIDE_Replay_7.aoe2record", &ranked(), &[sync(1000)])]);
    assert!(driver.until_shown("1 match"));
    ANSWER.store(true, Ordering::Relaxed);
    assert!(driver.until_shown("Yes"));
}

#[test]
fn test_268_an_export_writes_n_a_for_a_drop_disconnect_awaited() {
    let csv = recordings_csv(&[awaited("exported_drop")]);
    assert!(csv.lines().nth(1).unwrap().ends_with("Ranked,N/A,No"));
}

#[test]
fn test_269_a_fetch_of_recordings_does_not_ask_ageofempires_com_about_their_matches() {
    let mut server = Server::with(vec![listed(42, "rm_1v1")]);
    let wanted = (FetchCount::default(), FetchKind::Ranked1v1);
    let folder = downloads("asked_after_fetch");
    fetch(PROFILE, wanted, &folder, &mut |request| server.ask(request), &mut |_| {}).unwrap();
    assert!(!server.asked.iter().any(|request| request.url.contains("GetMatchDetail")));
}

#[test]
fn test_270_winner_shows_a_spinner_while_ageofempires_com_has_not_answered() {
    assert!(awaited("winner_spinner").recording.awaits_winner());
}

#[test]
fn test_271_check_for_drops_asks_about_a_recording_whose_drop_disconnect_is_n_a() {
    let list = checked("checked", None, &[sync(1000), resign(2)]);
    assert_eq!(list.due().iter().map(|query| query.id).collect::<Vec<u64>>(), [7]);
}

#[test]
fn test_272_the_window_has_the_button_check_for_drops() {
    assert!(Driver::new().shows("Check for drops"));
}

#[test]
fn test_288_the_message_gives_the_number_of_recordings_whose_match_was_not_asked_about() {
    let mut answers = vec![Err(Failure::NoContent), Err(Failure::TooMany(None))];
    let message = fetch_match_data(&queries(3), &mut |_| answers.remove(0), &mut |_| {}).unwrap();
    assert!(message.ends_with("Recordings not asked about: 2."));
}

#[test]
fn test_289_a_match_data_fetch_shows_its_progress() {
    let progress = Progress { stage: Stage::MatchData, done: 1, total: 2 };
    assert_eq!(progress.to_string(), "Fetching match data... (1/2)");
}

#[test]
fn test_290_the_progress_counts_the_recordings_asked_about_so_far() {
    let mut counted = Vec::new();
    fetch_match_data(&queries(2), &mut |_| Err(Failure::NoContent), &mut |told| {
        if let Told::Progress(progress) = told {
            counted.push(progress.done);
        }
    });
    assert_eq!(counted, [1, 2]);
}

#[test]
fn test_291_check_for_drops_asks_about_a_recording_not_dropped_whose_winner_is_n_a() {
    assert_eq!(checked("no_winner", Some(false), &[sync(1000)]).due().len(), 1);
}

#[test]
fn test_292_check_for_drops_does_not_ask_about_a_recording_whose_drop_and_winner_are_known() {
    assert!(checked("known", Some(false), &[sync(1000), resign(2)]).due().is_empty());
}

#[test]
fn test_293_check_for_drops_does_not_ask_about_a_recording_whose_drop_disconnect_is_yes() {
    assert!(checked("dropped", Some(true), &[sync(1000)]).due().is_empty());
}

#[test]
fn test_294_a_recording_awaited_when_the_match_data_fetch_ends_shows_no_spinner() {
    let mut list = checked("released", None, &[sync(1000)]);
    list.release();
    assert!(!Column::DropDisconnect.awaits(&list.recordings[0].recording));
}

#[test]
fn test_313_drop_disconnect_shows_no_spinner_once_an_answer_that_does_not_say_has_come() {
    let mut list = checked("not_said", None, &[sync(1000)]);
    let query = list.due().remove(0);
    list.answered(&query.path, &query.ask(&mut |_| Err(Failure::NotFound)).unwrap());
    assert!(!Column::DropDisconnect.awaits(&list.recordings[0].recording));
}
