#[path = "../gui/driver.rs"]
mod driver;
#[path = "replays.rs"]
mod replays;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use aoe2_rec_parser::gui::dialogs::options::Options;
use aoe2_rec_parser::{Asks, AutoRetry, Failure};
use driver::Driver;
use replays::batch;

struct Site {
    open: AtomicBool,
    asked: AtomicUsize,
}

static SITES: [Site; 8] = [const { Site { open: AtomicBool::new(false), asked: AtomicUsize::new(0) } }; 8];
static NAP_OVER: AtomicBool = AtomicBool::new(false);

fn held_until(open: &AtomicBool) {
    while !open.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn held_back<const SITE: usize>() -> Asks {
    Box::new(|_| {
        SITES[SITE].asked.fetch_add(1, Ordering::Relaxed);
        held_until(&SITES[SITE].open);
        Err(Failure::NoContent)
    })
}

fn refusing<const SITE: usize>() -> Asks {
    Box::new(|_| {
        SITES[SITE].asked.fetch_add(1, Ordering::Relaxed);
        Err(Failure::TooMany(None))
    })
}

fn refusing_once<const SITE: usize>() -> Asks {
    Box::new(|_| {
        let first = SITES[SITE].asked.fetch_add(1, Ordering::Relaxed) == 0;
        Err(if first { Failure::TooMany(None) } else { Failure::NoContent })
    })
}

fn open(site: usize) {
    SITES[site].open.store(true, Ordering::Relaxed);
}

fn asked(site: usize) -> usize {
    SITES[site].asked.load(Ordering::Relaxed)
}

fn ticked() -> Options {
    Options { match_data: true, ..Options::default() }
}

fn unretried() -> Options {
    Options { auto_retry: AutoRetry(false), ..ticked() }
}

fn fetching(dir: &str, make: fn() -> Asks, count: u32) -> Driver {
    let mut driver = Driver::on(ticked(), make, |_| {});
    driver.drop_files(&batch(dir, count));
    driver.until_shown("Cancel Fetch");
    driver
}

fn refused(dir: &str, make: fn() -> Asks) -> Driver {
    let mut driver = Driver::on(unretried(), make, |_| {});
    driver.drop_files(&batch(dir, 2));
    driver.until(|driver| driver.mentions("not asked about"));
    driver
}

#[test]
fn test_295_a_match_data_fetch_starts_when_the_whole_batch_has_been_loaded() {
    let mut driver = Driver::on(ticked(), held_back::<0>, |_| {});
    driver.drop_files(&batch("whole_batch", 2));
    let shown = driver.until_shown("Fetching match data... (0/2)");
    open(0);
    assert!(shown);
}

#[test]
fn test_296_the_wait_after_a_429_is_shown_during_a_match_data_fetch() {
    let mut driver = Driver::on(ticked(), refusing::<1>, |_| held_until(&NAP_OVER));
    driver.drop_files(&batch("retrying", 1));
    let shown = driver.until_shown("Retrying in 60 seconds...");
    NAP_OVER.store(true, Ordering::Relaxed);
    assert!(shown);
}

#[test]
fn test_297_cancel_fetch_is_shown_while_match_data_is_fetched() {
    let driver = fetching("cancel_shown", held_back::<2>, 1);
    open(2);
    assert!(driver.shows("Cancel Fetch"));
}

#[test]
fn test_298_cancel_fetch_stops_the_match_data_fetch() {
    let mut driver = fetching("cancel_stops", held_back::<3>, 2);
    driver.click("Cancel Fetch");
    open(3);
    driver.until(|driver| !driver.shows("Cancel Fetch"));
    assert_eq!(asked(3), 1);
}

#[test]
fn test_299_a_429_not_made_again_is_shown_as_too_many_requests() {
    assert!(refused("too_many_shown", refusing::<4>).mentions("the server received too many requests"));
}

#[test]
fn test_300_no_request_is_sent_for_the_other_recordings_awaited_after_a_429_not_made_again() {
    let mut driver = refused("too_many_stops", refusing::<5>);
    driver.frames(5);
    assert_eq!(asked(5), 1);
}

#[test]
fn test_301_check_for_drops_is_not_shown_while_outcome_data_is_fetched_automatically() {
    assert!(!Driver::with(ticked()).shows("Check for drops"));
}

#[test]
fn test_302_check_for_drops_is_disabled_while_match_data_is_fetched() {
    let mut driver = Driver::on(Options::default(), held_back::<6>, |_| {});
    driver.drop_files(&batch("disabled", 1));
    driver.until_shown("1 match");
    driver.click("Check for drops");
    let faded = driver.until_shown("Cancel Fetch") && driver.faded("Check for drops");
    open(6);
    assert!(faded);
}

#[test]
fn test_314_a_request_of_a_match_data_fetch_is_made_again_after_a_429() {
    let mut driver = Driver::on(ticked(), refusing_once::<7>, |_| {});
    driver.drop_files(&batch("made_again", 1));
    assert!(driver.until_shown("Yes"));
}
