#[path = "../gui/driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use aoe2_rec_parser::gui::dialogs::options::Options;
use aoe2_rec_parser::gui::window::Window;
use aoe2_rec_parser::{Asks, Failure, Net, played_last};
use driver::Driver;
use eframe::egui::Rect;
use synthetic::{Game, recording, sync};

static ASKED: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];

fn counting<const COUNT: usize>() -> Asks {
    Box::new(|_| {
        ASKED[COUNT].fetch_add(1, Ordering::Relaxed);
        Err(Failure::NoContent)
    })
}

fn asked(count: usize) -> usize {
    ASKED[count].load(Ordering::Relaxed)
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

fn started(home: PathBuf, options: Options, make: fn() -> Asks) -> Driver {
    let net = Net { make, ..Net::default() };
    let mut driver = Driver::of(Window::with(options).on(net).starting_in(home));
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
fn test_273_the_recordings_played_last_are_those_loaded_at_startup() {
    let folder = savegame(&home("last"));
    let games = [("old.aoe2record", 100), ("new.aoe2record", 300), ("middle.aoe2record", 200)];
    games.iter().for_each(|(name, at)| played(&folder, name, *at));
    assert_eq!(played_last(&folder, 2), [folder.join("new.aoe2record"), folder.join("middle.aoe2record")]);
}

#[test]
fn test_274_open_local_recs_on_app_startup_stands_under_the_header_startup() {
    let driver = global_tab();
    let (header, checkbox) = (driver.place_of("Startup"), driver.place_of("Open local recs on app startup"));
    assert!(header.bottom() < checkbox.top() && checkbox.bottom() < driver.place_of("Time").top());
}

#[test]
fn test_275_no_match_data_is_fetched_for_a_batch_loaded_while_the_checkbox_is_unticked() {
    let mut driver = started(with_one("unasked"), Options::default(), counting::<0>);
    driver.frames(5);
    assert_eq!(asked(0), 0);
}

const AUTOMATIC: &str = "Automatically fetch outcome data on loaded recs";

#[test]
fn test_303_the_outcome_data_checkbox_stands_directly_after_open_local_recs_on_app_startup() {
    let driver = global_tab();
    let (above, below) = (driver.place_of("Open local recs on app startup"), driver.place_of(AUTOMATIC));
    let between = |place: &Rect| place.left() == above.left() && above.top() < place.top() && place.top() < below.top();
    assert!(above.top() < below.top() && !driver.texts().iter().any(|(_, place)| between(place)));
}

#[test]
fn test_304_the_outcome_data_checkbox_is_unticked_when_no_setting_was_saved() {
    assert!(!Options::default().match_data);
}

#[test]
fn test_305_match_data_is_fetched_for_the_batch_loaded_at_startup_while_the_checkbox_is_ticked() {
    let options = Options { match_data: true, ..Options::default() };
    let mut driver = started(with_one("asked"), options, counting::<1>);
    assert!(driver.until(|_| asked(1) == 1));
}
