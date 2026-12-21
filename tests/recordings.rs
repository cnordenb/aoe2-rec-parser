mod synthetic;

use std::fs::{self};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use aoe2_rec_parser::gui::loader::parsing;
use aoe2_rec_parser::{
    Collection, Column, GameLength, Mode, PlayedAt, Progress, SaveIn, Selected, Stage, TITLE, Told, parse,
    savegame_folder,
};
use synthetic::{Game, action, chat, checksum_sync, recording, sync, view_lock};

#[test]
fn test_040_date_played_is_shown_as_iso_date_and_time_in_utc() {
    assert_eq!(PlayedAt::from_unix(951_782_400).to_string(), "2000-02-29 00:00:00 UTC");
}

#[test]
fn test_041_game_length_is_the_in_game_time_of_every_sync() {
    let operations = [sync(104), view_lock(), action(12), checksum_sync(13), chat("{}"), sync(883)];
    assert_eq!(parse(&recording(&Game::default(), &operations)).unwrap().length, GameLength::from_millis(1000));
}

fn write(dir: &str, name: &str, bytes: &[u8]) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(dir);
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join(name);
    fs::write(&path, bytes).unwrap();
    path
}

fn at_time(timestamp: u32) -> Game {
    Game { timestamp, ..Game::default() }
}

fn lasting(dir: &str, millis: u32) -> PathBuf {
    write(dir, &format!("{millis}.aoe2record"), &recording(&Game::default(), &[sync(millis)]))
}

fn many(dir: &str, count: u32) -> Vec<PathBuf> {
    (1..=count).map(|millis| lasting(dir, millis)).collect()
}

fn lengths(held: &Collection) -> Vec<u64> {
    held.recordings.iter().map(|held| held.recording.length.millis()).collect()
}

#[test]
fn test_042_the_recordings_skipped_for_the_limit_are_named() {
    let mut held = Collection::default();
    held.open(&many("skipped", 502), Mode::Replace);
    assert_eq!(held.skipped, vec!["501.aoe2record", "502.aoe2record"]);
}

#[test]
fn test_043_new_recordings_replace_those_held_by_default() {
    let mut held = Collection::default();
    held.open(&[lasting("replaced", 1)], Mode::default());
    held.open(&[lasting("replaced", 2)], Mode::default());
    assert_eq!(lengths(&held), vec![2]);
}

#[test]
fn test_044_loading_shows_its_progress() {
    assert_eq!(Progress { stage: Stage::Parsing, done: 2, total: 5 }.to_string(), "Parsing 2/5");
}

#[test]
fn test_316_the_progress_of_loading_starts_with_no_recording_loaded() {
    assert_eq!(parsing(many("progress_start", 2)).1.to_string(), "Parsing 0/2");
}

#[test]
fn test_317_the_progress_of_loading_counts_each_recording_loaded() {
    let mut shown = Vec::new();
    let mut report = |told| {
        if let Told::Progress(progress) = told {
            shown.push(progress.to_string());
        }
    };
    parsing(many("progress_counted", 2)).0(&mut report, &AtomicBool::new(false));
    assert_eq!(shown, ["Parsing 1/2", "Parsing 2/2"]);
}

#[test]
fn test_045_the_window_has_its_title() {
    assert_eq!(TITLE, "AoE2 Rec Parser");
}

#[test]
fn test_046_clear_removes_every_recording() {
    let mut held = Collection::default();
    held.open(&many("cleared", 2), Mode::Replace);
    held.clear();
    assert_eq!(held.recordings.len(), 0);
}

#[test]
fn test_047_remove_selected_removes_every_ticked_recording() {
    let mut held = Collection::default();
    held.open(&many("remove_ticked", 3), Mode::Replace);
    held.toggle(0);
    held.toggle(2);
    held.remove_ticked();
    assert_eq!(lengths(&held), vec![2]);
}

fn home(name: &str) -> PathBuf {
    let home = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::remove_dir_all(&home).ok();
    fs::create_dir_all(home.join("Games").join("Age of Empires 2 DE").join("logs")).unwrap();
    home
}

#[test]
fn test_048_dismiss_errors_removes_the_recordings_skipped() {
    let mut held = Collection::default();
    held.open(&many("dismiss_skipped", 501), Mode::Replace);
    held.dismiss();
    assert!(held.skipped.is_empty());
}

fn alice_picked(dir: &str) -> Collection {
    let mut held = Collection::default();
    held.open(&many(dir, 1), Mode::Replace);
    held.pick(Selected { name: Some(String::from("Alice")), profile_id: Some(1001) });
    held
}

#[test]
fn test_049_clear_clears_the_selected_player() {
    let mut held = alice_picked("clear_clears");
    held.clear();
    assert_eq!(held.player, None);
}

#[test]
fn test_050_a_fetch_starting_clears_the_selected_player() {
    let mut held = alice_picked("fetch_clears");
    held.start_fetch(Mode::Replace);
    assert_eq!(held.player, None);
}

fn saved_in(save_in: &SaveIn, home: &Path) -> Result<PathBuf, String> {
    save_in.folder(savegame_folder(home))
}

#[test]
fn test_051_a_saved_setting_of_downloads_is_local() {
    assert_eq!(serde_json::from_str::<SaveIn>("\"Downloads\"").ok(), Some(SaveIn::Local));
}

#[test]
fn test_052_custom_saves_fetched_recordings_in_its_folder() {
    let custom = SaveIn::Custom(PathBuf::from("chosen"));
    assert_eq!(saved_in(&custom, &home("save_custom")), Ok(PathBuf::from("chosen")));
}

#[test]
fn test_053_fetched_recordings_are_saved_in_local_by_default() {
    assert_eq!(SaveIn::default(), SaveIn::Local);
}

#[test]
fn test_054_local_with_no_savegame_folder_says_so() {
    let expected = Err(String::from("savegame folder cannot be found"));
    assert_eq!(saved_in(&SaveIn::Local, &home("save_no_savegame")), expected);
}

#[test]
fn test_309_sorting_by_date_played_puts_the_recording_played_first_first() {
    let played = |at: u32| write("by_date", &format!("{at}.aoe2record"), &recording(&at_time(at), &[sync(1000)]));
    let mut held = Collection::default();
    held.open(&[played(200), played(100)], Mode::Replace);
    held.sort(Column::DatePlayed);
    assert_eq!(held.recordings[0].recording.played_at, PlayedAt::from_unix(100));
}
