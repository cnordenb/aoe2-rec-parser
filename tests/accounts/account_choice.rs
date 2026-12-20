#[path = "../gui/driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::{Path, PathBuf};

use aoe2_rec_parser::gui::dialogs::options::Options;
use aoe2_rec_parser::gui::window::Window;
use aoe2_rec_parser::{Asks, Failure, account_name, savegame_of};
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
fn test_575_the_first_start_with_more_than_one_savegame_folder_asks_which_account_to_use() {
    assert!(started("asked").shows(QUESTION));
}

#[test]
fn test_576_the_question_names_each_account_by_its_player_name() {
    assert!(started("named").shows("Bob"));
}

#[test]
fn test_577_the_player_name_of_an_account_is_asked_for_by_the_steam_id_of_its_folder() {
    let mut asked = Vec::new();
    account_name(FIRST, &mut |request| {
        asked.push(request.url.clone());
        Err(Failure::NotFound)
    });
    assert_eq!(asked, ["https://data.aoe2companion.com/api/profiles?steam_id=76561198000000001"]);
}

#[test]
fn test_578_the_savegame_folder_is_that_of_the_account_chosen() {
    let mut driver = started("chosen");
    driver.click("Alice");
    assert!(driver.until_shown("1 match"));
}

#[test]
fn test_579_the_account_chosen_is_kept_between_runs() {
    let chosen = Options { account: Some(String::from(SECOND)), ..Options::default() };
    let saved: Options = serde_json::from_str(&serde_json::to_string(&chosen).unwrap()).unwrap();
    let home = two_accounts("kept");
    assert_eq!(savegame_of(&home, saved.account.as_deref()), Some(account(&home, SECOND, 0)));
}
