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
    Asks, Collection, Failure, FetchCount, FetchKind, Held, Mode, fetch,
    load_held, recordings_csv,
};
use driver::Driver;
use server::{PROFILE, Server, downloads, listed};
use synthetic::{Game, recording, sync};

static ANSWER: AtomicBool = AtomicBool::new(false);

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

#[test]
fn test_267_drop_disconnect_shows_the_answer_once_ageofempires_com_has_answered() {
    let mut driver = Driver::asking(held_back);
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
fn test_269_a_recording_fetched_is_shown_before_ageofempires_com_has_answered() {
    let mut server = Server::with(vec![listed(42, "rm_1v1")]);
    let wanted = (FetchCount::default(), FetchKind::Ranked1v1);
    let folder = downloads("asked_after_fetch");
    let batch = fetch(PROFILE, wanted, &folder, &mut |request| server.ask(request), &mut |_| {}).unwrap();
    assert!(batch.loaded[0].as_ref().unwrap().recording.awaited);
}

#[test]
fn test_270_winner_shows_a_spinner_while_ageofempires_com_has_not_answered() {
    assert!(awaited("winner_spinner").recording.awaits_winner());
}

#[test]
fn test_271_check_for_drops_asks_about_the_match_of_each_recording_held() {
    let mut list = Collection::default();
    list.accept(vec![Ok(replay("checked", &[sync(1000)]))], Mode::Replace);
    list.check_drops();
    assert_eq!(list.due().iter().map(|query| query.id).collect::<Vec<u64>>(), [7]);
}

#[test]
fn test_272_the_window_has_the_button_check_for_drops() {
    assert!(Driver::new().shows("Check for drops"));
}
