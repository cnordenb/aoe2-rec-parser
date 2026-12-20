#[path = "../gui/driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::PathBuf;

use aoe2_rec_parser::{Held, Site, load_held, reveal};
use driver::Driver;
use synthetic::{Game, recording, sync};

const ITEMS: [&str; 4] = [
    "Open containing folder",
    "View match in ageofempires.com",
    "View match in aoe2insights.com",
    "View match in aoe2companion.com",
];

fn saved(dir: &str, name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("row_menu").join(dir);
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join(name);
    fs::write(&path, recording(&Game::default(), &[sync(1000)])).unwrap();
    path
}

fn replay(dir: &str) -> Held {
    load_held(&saved(dir, "AgeIIDE_Replay_42.aoe2record")).unwrap()
}

fn menu(dir: &str) -> Driver {
    let mut driver = Driver::new();
    driver.drop_files(&[saved(dir, "a.aoe2record")]);
    assert!(driver.until_shown("Arabia"));
    driver.right_click("Arabia");
    driver
}

#[test]
fn test_237_the_items_of_the_menu_stand_in_their_order() {
    let driver = menu("order");
    let tops: Vec<f32> = ITEMS.iter().map(|item| driver.place_of(item).top()).collect();
    assert!(tops.is_sorted_by(|above, below| above < below));
}

#[test]
fn test_238_open_containing_folder_selects_the_file_in_the_file_manager() {
    let path = saved("selected", "a.aoe2record");
    let command = reveal(&path);
    let asked: Vec<_> = std::iter::once(command.get_program()).chain(command.get_args()).collect();
    assert_eq!(asked, ["explorer".as_ref(), "/select,".as_ref(), path.as_os_str()]);
}

#[test]
fn test_239_view_match_in_ageofempires_com_opens_the_matchs_page() {
    let expected = "https://www.ageofempires.com/stats/match-details/?matchId=42&game=age2&profileId=1001";
    assert_eq!(Site::AgeOfEmpires.page(&replay("page_site")).as_deref(), Some(expected));
}

#[test]
fn test_240_view_match_in_aoe2insights_com_opens_the_matchs_page() {
    let page = Site::Insights.page(&replay("page_insights"));
    assert_eq!(page.as_deref(), Some("https://www.aoe2insights.com/match/42/"));
}

#[test]
fn test_241_view_match_in_aoe2companion_com_opens_the_matchs_page() {
    let page = Site::Companion.page(&replay("page_companion"));
    assert_eq!(page.as_deref(), Some("https://www.aoe2companion.com/matches/42"));
}
