#[path = "../gui/driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use aoe2_rec_parser::gui::dialogs::options::Options;
use aoe2_rec_parser::gui::window::Window;
use aoe2_rec_parser::{Asks, Failure, Net};
use driver::Driver;
use synthetic::{Game, recording, sync};

const FIRST: &str = "76561198000000001";
const SECOND: &str = "76561198000000002";
const QUESTION: &str = "Which account's savegame folder should be used?";

fn named(steam: &str) -> Vec<u8> {
    let name = if steam == FIRST { "Alice" } else { "Bob" };
    format!("{{\"profiles\":[{{\"name\":\"{name}\"}}]}}").into_bytes()
}

fn naming() -> Asks {
    Box::new(|request| request.url.rsplit('=').next().map(named).ok_or(Failure::NotFound))
}

static REFUSED: AtomicBool = AtomicBool::new(false);
static NAPS: AtomicUsize = AtomicUsize::new(0);
static UNTICKED_NAPS: AtomicUsize = AtomicUsize::new(0);

fn refusing_once() -> Asks {
    let mut naming = naming();
    Box::new(move |request| {
        if REFUSED.swap(true, Ordering::Relaxed) { naming(request) } else { Err(Failure::TooMany(None)) }
    })
}

fn counted(_: Duration) {
    NAPS.fetch_add(1, Ordering::Relaxed);
}

fn counted_unticked(_: Duration) {
    UNTICKED_NAPS.fetch_add(1, Ordering::Relaxed);
}

fn account(home: &Path, steam: &str, recordings: u32) -> PathBuf {
    let folder = home.join("Games").join("Age of Empires 2 DE").join(steam).join("savegame");
    fs::create_dir_all(&folder).unwrap();
    for at in 1..=recordings {
        let game = Game { timestamp: 1_700_000_000 + at, ..Game::default() };
        fs::write(folder.join(format!("game{at}.aoe2record")), recording(&game, &[sync(1000)])).unwrap();
    }
    folder
}

fn two_accounts(name: &str) -> PathBuf {
    let home = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("accounts").join(name);
    fs::remove_dir_all(&home).ok();
    account(&home, FIRST, 1);
    account(&home, SECOND, 2);
    home
}

fn named_on(name: &str, options: Options, net: Net) -> Driver {
    let mut driver = Driver::of(Window::with(options).on(net).starting_in(two_accounts(name)));
    driver.until(|driver| driver.shows("Alice") && driver.shows("Bob"));
    driver
}

fn started(name: &str) -> Driver {
    let options = Options { duplicates: true, ..Options::default() };
    named_on(name, options, Net { make: naming, ..Net::default() })
}

#[test]
fn test_276_the_first_start_with_more_than_one_savegame_folder_asks_which_account_to_use() {
    assert!(started("asked").shows(QUESTION));
}

#[test]
fn test_277_the_savegame_folder_is_that_of_the_account_chosen() {
    let mut driver = started("chosen");
    driver.click("Alice");
    assert!(driver.until_shown("1 match"));
}

#[test]
fn test_306_a_request_for_the_player_name_of_an_account_is_made_again_after_a_429() {
    let net = Net { make: refusing_once, nap: |_| {}, ..Net::default() };
    let driver = named_on("retried", Options::default(), net);
    assert!(driver.shows("Alice") && driver.shows("Bob"));
}

#[test]
fn test_307_a_request_for_the_player_name_of_an_account_waits_the_request_delay() {
    let net = Net { make: naming, nap: counted, ..Net::default() };
    named_on("delayed", Options { delay_on: true, ..Options::default() }, net);
    assert!(NAPS.load(Ordering::Relaxed) > 0);
}

#[test]
fn test_315_a_request_is_not_delayed_while_the_delay_checkbox_is_unticked() {
    let net = Net { make: naming, nap: counted_unticked, ..Net::default() };
    named_on("undelayed", Options::default(), net);
    assert_eq!(UNTICKED_NAPS.load(Ordering::Relaxed), 0);
}
