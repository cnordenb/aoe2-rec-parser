#[path = "../gui/driver.rs"]
mod driver;
#[path = "../fetch/server.rs"]
mod server;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use aoe2_rec_parser::{
    Asks, Collection, Column, Failure, FetchCount, FetchKind, Held, Mode, Selected, SteamId, Violation, fetch,
    load_held, make_report, players_csv, recordings_csv,
};
use driver::Driver;
use server::{PROFILE, Server, downloads, listed};
use synthetic::{Game, recording, resign, sync};

static ANSWER: AtomicBool = AtomicBool::new(false);

fn silent() -> Asks {
    Box::new(|_| {
        std::thread::sleep(Duration::from_secs(5));
        Err(Failure::Cancelled)
    })
}

fn held_back() -> Asks {
    Box::new(|_| {
        while !ANSWER.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(5));
        }
        Err(Failure::NoContent)
    })
}

fn saved(dir: &str, name: &str, game: &Game, operations: &[Vec<u8>]) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("asking").join(dir);
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join(name);
    fs::write(&path, recording(game, operations)).unwrap();
    path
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

fn alice() -> Selected {
    Selected { name: Some(String::from("Alice")), profile_id: Some(1001) }
}

fn sorted_last(dir: &str, column: Column, other: Held) -> String {
    let mut list = Collection::default();
    list.accept(vec![Ok(awaited(dir)), Ok(other)], Mode::Replace);
    list.pick(alice());
    list.sort(column);
    list.recordings[1].file.clone()
}

fn report_of(held: &[Held], violation: Violation) -> Result<(), String> {
    make_report(held, &alice(), &SteamId::Missing, violation, None).map(|_| ())
}

#[test]
fn test_548_a_recording_opened_is_shown_before_ageofempires_com_has_answered() {
    let mut driver = Driver::asking(silent);
    driver.drop_files(&[saved("shown", "AgeIIDE_Replay_7.aoe2record", &ranked(), &[sync(1000)])]);
    assert!(driver.until_shown("1 match"));
}

#[test]
fn test_549_drop_disconnect_shows_a_spinner_while_ageofempires_com_has_not_answered() {
    let mut driver = Driver::asking(silent);
    driver.drop_files(&[saved("spinner", "AgeIIDE_Replay_7.aoe2record", &ranked(), &[sync(1000)])]);
    assert!(driver.until_shown("1 match") && !driver.shows("N/A"));
}

#[test]
fn test_550_drop_disconnect_shows_the_answer_once_ageofempires_com_has_answered() {
    let mut driver = Driver::asking(held_back);
    driver.drop_files(&[saved("answered", "AgeIIDE_Replay_7.aoe2record", &ranked(), &[sync(1000)])]);
    assert!(driver.until_shown("1 match"));
    ANSWER.store(true, Ordering::Relaxed);
    assert!(driver.until_shown("Yes"));
}

#[test]
fn test_551_a_recording_that_names_no_match_shows_no_spinner() {
    let mut held = load_held(&saved("unnamed", "a.aoe2record", &ranked(), &[sync(1000)])).unwrap();
    held.await_site();
    assert!(!Column::DropDisconnect.awaits(&held.recording));
}

#[test]
fn test_552_a_row_awaiting_drop_disconnect_is_sorted_as_n_a() {
    let mut yes = replay("sorted_drop", &[sync(1000)]);
    (yes.file, yes.recording.dropped) = (String::from("yes"), Some(true));
    assert_eq!(sorted_last("sorted_drop", Column::DropDisconnect, yes), "yes");
}

#[test]
fn test_553_a_report_takes_a_recording_awaiting_drop_disconnect_as_n_a() {
    let held: Vec<Held> = (0..5).map(|_| awaited("reported_drop")).collect();
    assert_eq!(report_of(&held, Violation::DisconnectAbuse), Err(String::from("no violating matches found")));
}

#[test]
fn test_554_an_export_writes_n_a_for_a_drop_disconnect_awaited() {
    let csv = recordings_csv(&[awaited("exported_drop")]);
    assert!(csv.lines().nth(1).unwrap().ends_with("Ranked,N/A,No"));
}

#[test]
fn test_555_a_recording_fetched_is_shown_before_ageofempires_com_has_answered() {
    let mut server = Server::with(vec![listed(42, "rm_1v1")]);
    let wanted = (FetchCount::default(), FetchKind::Ranked1v1);
    let folder = downloads("asked_after_fetch");
    let batch = fetch(PROFILE, wanted, &folder, &mut |request| server.ask(request), &mut |_| {}).unwrap();
    assert!(batch.loaded[0].as_ref().unwrap().recording.awaited);
}

#[test]
fn test_556_winner_shows_a_spinner_while_ageofempires_com_has_not_answered() {
    assert!(awaited("winner_spinner").recording.awaits_winner());
}

#[test]
fn test_557_outcome_shows_a_spinner_while_ageofempires_com_has_not_answered() {
    assert!(Column::Outcome.awaits(&awaited("outcome_spinner").recording));
}

#[test]
fn test_558_winner_is_n_a_when_ageofempires_com_answered_with_no_result() {
    let mut held = awaited("no_result");
    let verdict = held.query().unwrap().ask(&mut |_| Ok(b"null".to_vec()));
    held.recording.answer(&verdict);
    assert_eq!(held.recording.match_rows().into_iter().find(|(label, _)| *label == "Winner").unwrap().1, "N/A");
}

#[test]
fn test_559_a_row_awaiting_its_winner_is_sorted_as_n_a() {
    let mut lost = replay("sorted_winner", &[sync(1000), resign(1)]);
    lost.file = String::from("lost");
    assert_eq!(sorted_last("sorted_winner", Column::Outcome, lost), "AgeIIDE_Replay_7.aoe2record");
}

#[test]
fn test_560_a_report_takes_a_recording_awaiting_its_winner_as_one_with_no_winner() {
    assert!(report_of(&[awaited("reported_winner")], Violation::EloDeflation).is_err());
}

#[test]
fn test_561_an_export_writes_n_a_for_a_winner_awaited() {
    let csv = players_csv(&[awaited("exported_winner")]);
    assert!(csv.lines().nth(1).unwrap().ends_with("N/A"));
}

#[test]
fn test_562_check_for_drops_asks_about_the_match_of_each_recording_held() {
    let mut list = Collection::default();
    list.accept(vec![Ok(replay("checked", &[sync(1000)]))], Mode::Replace);
    list.check_drops();
    assert_eq!(list.due().iter().map(|query| query.id).collect::<Vec<u64>>(), [7]);
}

#[test]
fn test_563_the_window_has_the_button_check_for_drops() {
    assert!(Driver::new().shows("Check for drops"));
}
