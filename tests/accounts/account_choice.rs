#[path = "../gui/driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::{Path, PathBuf};

use aoe2_rec_parser::gui::dialogs::options::Options;
use aoe2_rec_parser::gui::window::Window;
use aoe2_rec_parser::{Asks, Failure};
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

fn started(name: &str) -> Driver {
    let options = Options { duplicates: true, ..Options::default() };
    let mut driver = Driver::of(Window::with(options).asking(naming).starting_in(two_accounts(name)));
    driver.until_shown("Alice");
    driver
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
