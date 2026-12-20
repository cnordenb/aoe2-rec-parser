#[path = "../gui/driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use aoe2_rec_parser::gui::dialogs::options::Options;
use aoe2_rec_parser::gui::window::Window;
use aoe2_rec_parser::{Asks, Failure, played_last};
use driver::Driver;
use synthetic::{Game, recording, sync};

static ASKED: AtomicUsize = AtomicUsize::new(0);

fn counting() -> Asks {
    Box::new(|_| {
        ASKED.fetch_add(1, Ordering::Relaxed);
        Err(Failure::NoContent)
    })
}

fn home(name: &str) -> PathBuf {
    let home = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("startup").join(name);
    fs::remove_dir_all(&home).ok();
    fs::create_dir_all(&home).unwrap();
    home
}

fn savegame(home: &Path) -> PathBuf {
    let folder = home.join("Games").join("Age of Empires 2 DE").join("76561198000000001").join("savegame");
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn played(folder: &Path, name: &str, timestamp: u32) {
    fs::write(folder.join(name), recording(&Game { timestamp, ..Game::default() }, &[sync(1000)])).unwrap();
}

fn with_one(name: &str) -> PathBuf {
    let home = home(name);
    played(&savegame(&home), "AgeIIDE_Replay_7.aoe2record", 1_700_000_000);
    home
}

fn started(home: PathBuf, options: Options) -> Driver {
    let mut driver = Driver::of(Window::with(options).asking(counting).starting_in(home));
    driver.until_shown("1 match");
    driver
}

fn global_tab() -> Driver {
    let mut driver = Driver::new();
    driver.click("Options");
    driver.click("Global");
    driver
}

#[test]
fn test_564_the_recordings_played_last_are_those_loaded_at_startup() {
    let folder = savegame(&home("last"));
    let games = [("old.aoe2record", 100), ("new.aoe2record", 300), ("middle.aoe2record", 200)];
    games.iter().for_each(|(name, at)| played(&folder, name, *at));
    assert_eq!(played_last(&folder, 2), [folder.join("new.aoe2record"), folder.join("middle.aoe2record")]);
}

#[test]
fn test_565_the_recordings_of_the_savegame_folder_are_loaded_when_the_application_starts() {
    assert!(started(with_one("loaded"), Options::default()).shows("1 match"));
}

#[test]
fn test_566_the_global_tab_has_the_checkbox_open_local_recs_on_app_startup() {
    assert!(global_tab().shows("Open local recs on app startup"));
}

#[test]
fn test_567_the_global_tab_has_the_header_startup() {
    assert!(global_tab().shows("Startup"));
}

#[test]
fn test_568_the_header_startup_stands_above_every_other_header_of_the_global_tab() {
    let driver = global_tab();
    assert!(driver.place_of("Startup").bottom() < driver.place_of("Time").top());
}

#[test]
fn test_569_open_local_recs_on_app_startup_stands_under_the_header_startup() {
    let driver = global_tab();
    let (header, checkbox) = (driver.place_of("Startup"), driver.place_of("Open local recs on app startup"));
    assert!(header.bottom() < checkbox.top() && checkbox.bottom() < driver.place_of("Time").top());
}

#[test]
fn test_570_open_local_recs_on_app_startup_is_ticked_when_no_setting_was_saved() {
    assert!(Options::default().startup);
}

#[test]
fn test_571_no_recording_is_loaded_at_startup_while_the_checkbox_is_unticked() {
    let options = Options { startup: false, ..Options::default() };
    assert!(started(with_one("unticked"), options).shows("0 matches"));
}

#[test]
fn test_572_no_recording_is_loaded_at_startup_when_no_savegame_folder_is_found() {
    assert!(started(home("none"), Options::default()).shows("0 matches"));
}

#[test]
fn test_573_no_message_is_shown_at_startup_when_no_savegame_folder_is_found() {
    assert!(!started(home("silent"), Options::default()).mentions("cannot be found"));
}

#[test]
fn test_574_ageofempires_com_is_not_asked_about_a_recording_loaded_at_startup() {
    let mut driver = started(with_one("unasked"), Options::default());
    driver.frames(5);
    assert_eq!(ASKED.load(Ordering::Relaxed), 0);
}
