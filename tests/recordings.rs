mod synthetic;

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use aoe2_rec_parser::{
    Collection, Column, GameLength, Mode, PlayedAt, Progress, SaveIn, Selected, Stage, TITLE, parse, savegame_folder,
};
use synthetic::{Game, action, chat, checksum_sync, postgame, recording, sync, view_lock};

#[test]
fn test_080_date_played_is_read_from_the_recording() {
    let file = recording(&Game { timestamp: 1_792_256_955, ..Game::default() }, &[sync(100)]);
    assert_eq!(parse(&file).unwrap().played_at, PlayedAt::from_unix(1_792_256_955));
}

#[test]
fn test_081_date_played_is_shown_as_iso_date_and_time_in_utc() {
    assert_eq!(PlayedAt::from_unix(951_782_400).to_string(), "2000-02-29 00:00:00 UTC");
}

#[test]
fn test_082_game_length_is_the_in_game_time_of_every_sync() {
    let operations = [sync(104), view_lock(), action(12), checksum_sync(13), chat("{}"), sync(883)];
    assert_eq!(parse(&recording(&Game::default(), &operations)).unwrap().length, GameLength::from_millis(1000));
}

#[test]
fn test_083_game_length_is_shown_as_hours_minutes_and_seconds() {
    assert_eq!(GameLength::from_millis(3_725_999).to_string(), "01:02:05");
}

fn write(dir: &str, name: &str, bytes: &[u8]) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(dir);
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join(name);
    fs::write(&path, bytes).unwrap();
    path
}

fn good(dir: &str) -> PathBuf {
    write(dir, "good.aoe2record", &recording(&Game::default(), &[sync(1000)]))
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

fn broken(dir: &str) -> PathBuf {
    write(dir, "broken.aoe2record", b"not a recording")
}

#[test]
fn test_084_a_file_that_fails_is_named_with_the_reason() {
    let mut held = Collection::default();
    held.open(&[broken("named")], Mode::Replace);
    assert_eq!(held.errors[0].to_string(), "broken.aoe2record: the file is not a recording");
}

#[test]
fn test_085_the_valid_files_of_a_drop_load_when_others_fail() {
    let mut held = Collection::default();
    held.open(&[broken("mixed"), good("mixed")], Mode::Replace);
    assert_eq!(held.recordings.len(), 1);
}

#[test]
fn test_086_a_drop_that_loads_nothing_keeps_the_recordings_held() {
    let mut held = Collection::default();
    held.open(&[good("kept")], Mode::Replace);
    held.open(&[broken("kept")], Mode::Replace);
    assert_eq!(held.recordings.len(), 1);
}

#[test]
fn test_087_a_recording_that_ends_in_a_postgame_block_gives_its_length() {
    let file = recording(&Game::default(), &[sync(1000), postgame()]);
    assert_eq!(parse(&file).unwrap().length, GameLength::from_millis(1000));
}

#[test]
fn test_088_several_recordings_load_together() {
    let mut held = Collection::default();
    held.open(&many("several", 3), Mode::Replace);
    assert_eq!(held.recordings.len(), 3);
}

#[test]
fn test_089_at_most_500_recordings_are_held() {
    let mut held = Collection::default();
    held.open(&many("limit", 502), Mode::Replace);
    assert_eq!(held.recordings.len(), 500);
}

#[test]
fn test_090_the_recordings_skipped_for_the_limit_are_named() {
    let mut held = Collection::default();
    held.open(&many("skipped", 502), Mode::Replace);
    assert_eq!(held.skipped, vec!["501.aoe2record", "502.aoe2record"]);
}

#[test]
fn test_091_new_recordings_can_be_added_to_those_held() {
    let mut held = Collection::default();
    held.open(&[lasting("added", 1)], Mode::Replace);
    held.open(&[lasting("added", 2)], Mode::Add);
    assert_eq!(lengths(&held), vec![1, 2]);
}

#[test]
fn test_092_new_recordings_replace_those_held_by_default() {
    let mut held = Collection::default();
    held.open(&[lasting("replaced", 1)], Mode::default());
    held.open(&[lasting("replaced", 2)], Mode::default());
    assert_eq!(lengths(&held), vec![2]);
}

#[test]
fn test_093_loading_shows_its_progress() {
    assert_eq!(Progress { stage: Stage::Parsing, done: 2, total: 5 }.to_string(), "Parsing 2/5");
}

#[test]
fn test_094_the_window_has_its_title() {
    assert_eq!(TITLE, "AoE2 Rec Parser");
}

#[test]
fn test_095_clear_removes_every_recording() {
    let mut held = Collection::default();
    held.open(&many("cleared", 2), Mode::Replace);
    held.clear();
    assert_eq!(held.recordings.len(), 0);
}

#[test]
fn test_096_the_recording_list_has_its_columns() {
    let headings: Vec<&str> = Column::ALL.iter().map(|column| column.heading()).collect();
    let before = ["Date played", "Game version", "Map", "Length", "Team format", "Game type", "Ranked"];
    assert_eq!(headings, [&before[..], &["Drop/Disconnect", "Has chats", "Outcome", "APM", "Civilisation"]].concat());
}

#[test]
fn test_097_drop_disconnect_is_n_a_for_a_recording_that_names_no_match() {
    let game = parse(&recording(&Game::default(), &[sync(1000)])).unwrap();
    assert_eq!(Column::DropDisconnect.value(&game, None), "N/A");
}

#[test]
fn test_098_a_column_heading_sorts_the_list() {
    let mut held = Collection::default();
    held.open(&[lasting("sorted", 3), lasting("sorted", 1), lasting("sorted", 2)], Mode::Replace);
    held.sort(Column::Length);
    assert_eq!(lengths(&held), vec![1, 2, 3]);
}

#[test]
fn test_099_the_same_heading_again_reverses_the_sort() {
    let mut held = Collection::default();
    held.open(&[lasting("reversed", 3), lasting("reversed", 1), lasting("reversed", 2)], Mode::Replace);
    held.sort(Column::Length);
    held.sort(Column::Length);
    assert_eq!(lengths(&held), vec![3, 2, 1]);
}

#[test]
fn test_100_remove_takes_one_recording_away() {
    let mut held = Collection::default();
    held.open(&many("removed", 3), Mode::Replace);
    held.remove(1);
    assert_eq!(lengths(&held), vec![1, 3]);
}

#[test]
fn test_101_the_footer_bar_shows_the_number_of_matches() {
    let mut held = Collection::default();
    held.open(&many("counted", 12), Mode::Replace);
    assert_eq!(held.footer(), "12 matches");
}

#[test]
fn test_102_the_footer_bar_shows_one_match_in_the_singular() {
    let mut held = Collection::default();
    held.open(&many("single", 1), Mode::Replace);
    assert_eq!(held.footer(), "1 match");
}

fn ticks(held: &Collection) -> Vec<bool> {
    held.recordings.iter().map(|held| held.ticked).collect()
}

#[test]
fn test_103_clicking_an_unticked_checkbox_ticks_it() {
    let mut held = Collection::default();
    held.open(&many("ticked", 3), Mode::Replace);
    held.toggle(1);
    assert_eq!(ticks(&held), vec![false, true, false]);
}

#[test]
fn test_104_clicking_a_ticked_checkbox_unticks_it() {
    let mut held = Collection::default();
    held.open(&many("unticked", 3), Mode::Replace);
    held.toggle(0);
    held.toggle(1);
    held.toggle(1);
    assert_eq!(ticks(&held), vec![true, false, false]);
}

#[test]
fn test_105_remove_selected_removes_every_ticked_recording() {
    let mut held = Collection::default();
    held.open(&many("remove_ticked", 3), Mode::Replace);
    held.toggle(0);
    held.toggle(2);
    held.remove_ticked();
    assert_eq!(lengths(&held), vec![2]);
}

#[test]
fn test_106_remove_selected_is_enabled_only_while_a_checkbox_is_ticked() {
    let mut held = Collection::default();
    held.open(&many("any_ticked", 2), Mode::Replace);
    let before = held.any_ticked();
    held.toggle(0);
    assert_eq!([before, held.any_ticked()], [false, true]);
}

fn account(home: &Path, name: &str, age: u64) -> PathBuf {
    let savegame = home.join("Games").join("Age of Empires 2 DE").join(name).join("savegame");
    fs::create_dir_all(&savegame).unwrap();
    let file = File::create(savegame.join("MP Replay.aoe2record")).unwrap();
    file.set_modified(SystemTime::now() - Duration::from_secs(age)).unwrap();
    savegame
}

fn home(name: &str) -> PathBuf {
    let home = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::remove_dir_all(&home).ok();
    fs::create_dir_all(home.join("Games").join("Age of Empires 2 DE").join("logs")).unwrap();
    home
}

#[test]
fn test_107_the_savegame_folder_is_the_one_with_the_newest_recording() {
    let home = home("savegames");
    account(&home, "76561198000000001", 3600);
    let newest = account(&home, "76561198000000002", 60);
    assert_eq!(savegame_folder(&home), Some(newest));
}

#[test]
fn test_108_the_selected_player_stays_selected_when_another_recording_is_selected() {
    let mut held = Collection::default();
    held.open(&many("stays", 2), Mode::Replace);
    held.select(0);
    held.pick(Selected { name: Some(String::from("Alice")), profile_id: Some(1001) });
    held.select(1);
    assert_eq!(held.player, Some(Selected { name: Some(String::from("Alice")), profile_id: Some(1001) }));
}

#[test]
fn test_109_dismiss_errors_removes_the_files_that_could_not_be_loaded() {
    let mut held = Collection::default();
    held.open(&[broken("dismiss_errors")], Mode::Replace);
    held.dismiss();
    assert!(held.errors.is_empty());
}

#[test]
fn test_110_dismiss_errors_removes_the_recordings_skipped() {
    let mut held = Collection::default();
    held.open(&many("dismiss_skipped", 501), Mode::Replace);
    held.dismiss();
    assert!(held.skipped.is_empty());
}

#[test]
fn test_111_a_file_that_could_not_be_loaded_is_a_message_to_dismiss() {
    let mut held = Collection::default();
    held.open(&[broken("to_dismiss")], Mode::Replace);
    assert!(held.has_messages());
}

fn alice_picked(dir: &str) -> Collection {
    let mut held = Collection::default();
    held.open(&many(dir, 1), Mode::Replace);
    held.pick(Selected { name: Some(String::from("Alice")), profile_id: Some(1001) });
    held
}

#[test]
fn test_112_opening_recordings_clears_the_selected_player() {
    let mut held = alice_picked("opened_clears");
    held.open(&many("opened_clears_again", 1), Mode::Add);
    assert_eq!(held.player, None);
}

#[test]
fn test_113_clear_clears_the_selected_player() {
    let mut held = alice_picked("clear_clears");
    held.clear();
    assert_eq!(held.player, None);
}

#[test]
fn test_114_a_fetch_starting_clears_the_selected_player() {
    let mut held = alice_picked("fetch_clears");
    held.start_fetch(Mode::Replace);
    assert_eq!(held.player, None);
}

fn saved_in(save_in: &SaveIn, home: &Path) -> Result<PathBuf, String> {
    save_in.folder(Path::new("downloads"), home)
}

#[test]
fn test_115_downloads_saves_fetched_recordings_in_downloads() {
    assert_eq!(saved_in(&SaveIn::Downloads, &home("save_downloads")), Ok(PathBuf::from("downloads")));
}

#[test]
fn test_116_local_saves_fetched_recordings_in_the_savegame_folder() {
    let home = home("save_local");
    let savegame = account(&home, "76561198000000001", 60);
    assert_eq!(saved_in(&SaveIn::Local, &home), Ok(savegame));
}

#[test]
fn test_117_custom_saves_fetched_recordings_in_its_folder() {
    let custom = SaveIn::Custom(PathBuf::from("chosen"));
    assert_eq!(saved_in(&custom, &home("save_custom")), Ok(PathBuf::from("chosen")));
}

#[test]
fn test_118_fetched_recordings_are_saved_in_downloads_by_default() {
    assert_eq!(SaveIn::default(), SaveIn::Downloads);
}

#[test]
fn test_119_local_with_no_savegame_folder_says_so() {
    let expected = Err(String::from("savegame folder cannot be found"));
    assert_eq!(saved_in(&SaveIn::Local, &home("save_no_savegame")), expected);
}
