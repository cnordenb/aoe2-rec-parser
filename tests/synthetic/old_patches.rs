#[path = "mod.rs"]
mod synthetic;

use std::path::Path;

use aoe2_rec_parser::{load, parse};
use synthetic::{Game, SAVE_20_16, SAVE_37, SAVE_64_3, recording, sync};

#[test]
fn test_266_a_recording_of_save_version_64_3_gives_its_players() {
    let recording = parse(&recording(&Game { save: SAVE_64_3, ..Game::default() }, &[sync(1000)])).unwrap();
    let names: Vec<&str> = recording.players.iter().map(|player| player.name.as_str()).collect();
    assert_eq!(names, ["Alice", "Bob"]);
}

#[test]
fn test_267_a_recording_of_save_version_37_gives_its_map_size() {
    let game = Game { save: SAVE_37, map_dimension: 220, ..Game::default() };
    assert_eq!(parse(&recording(&game, &[sync(1000)])).unwrap().settings.map_size, Some("Large"));
}

#[test]
fn test_268_a_recording_of_save_version_37_gives_its_ai_difficulty() {
    let game = Game { save: SAVE_37, difficulty: 2, ..Game::default() };
    assert_eq!(parse(&recording(&game, &[sync(1000)])).unwrap().settings.ai_difficulty, Some("Moderate"));
}

#[test]
fn test_269_a_recording_without_a_date_played_shows_n_a() {
    let game = Game { save: SAVE_20_16, ..Game::default() };
    assert_eq!(parse(&recording(&game, &[sync(1000)])).unwrap().played_at.to_string(), "N/A");
}

#[test]
fn test_270_a_recording_of_save_version_20_16_gives_its_map_size() {
    let game = Game { save: SAVE_20_16, map_dimension: 220, ..Game::default() };
    assert_eq!(parse(&recording(&game, &[sync(1000)])).unwrap().settings.map_size, Some("Large"));
}

#[test]
#[ignore = "needs temp/test_261209.aoe2record, a real recording kept out of Git"]
fn test_271_a_real_recording_of_save_version_64_3_is_read() {
    let sample = load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("temp").join("test_261209.aoe2record")).unwrap();
    let size = sample.settings.map_size.unwrap_or_default();
    let read = format!("{} {size} {}", sample.played_at, sample.players.len());
    assert_eq!(read, "2025-06-16 15:26:18 UTC Large 8");
}
