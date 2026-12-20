#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::PathBuf;

use aoe2_rec_parser::gui::dialogs::options::Options;
use aoe2_rec_parser::{Column, load_held};
use synthetic::{Game, recording, sync};

fn match_id_of(file: &str) -> String {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("match_id");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join(file);
    fs::write(&path, recording(&Game::default(), &[sync(1000)])).unwrap();
    Column::MatchId.value(&load_held(&path).unwrap().recording, None)
}

#[test]
fn test_521_match_id_shows_the_number_in_the_file_name() {
    assert_eq!(match_id_of("AgeIIDE_Replay_42.aoe2record"), "42");
}

#[test]
fn test_522_match_id_is_n_a_for_a_file_name_without_such_a_number() {
    assert_eq!(match_id_of("MP Replay.aoe2record"), "N/A");
}

#[test]
fn test_523_match_id_is_hidden_when_no_setting_was_saved() {
    assert!(Options::default().hidden.contains(&Column::MatchId));
}
