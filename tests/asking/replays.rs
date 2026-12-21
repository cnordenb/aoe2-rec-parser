#![allow(dead_code)]

use std::fs;
use std::path::PathBuf;

use crate::synthetic::{Game, recording, sync};

pub fn saved(dir: &str, name: &str, game: &Game, operations: &[Vec<u8>]) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("asking").join(dir);
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join(name);
    fs::write(&path, recording(game, operations)).unwrap();
    path
}

pub fn batch(dir: &str, count: u32) -> Vec<PathBuf> {
    let replay = |number: u32| {
        let game = Game { timestamp: 1_700_000_000 + number, ..Game::default() };
        saved(dir, &format!("AgeIIDE_Replay_{number}.aoe2record"), &game, &[sync(1000)])
    };
    (1..=count).map(replay).collect()
}
