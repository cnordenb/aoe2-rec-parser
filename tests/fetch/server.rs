#![allow(dead_code)]

use std::path::PathBuf;

use aoe2_rec_parser::{Batch, Failure, Request};
use miniz_oxide::deflate::compress_to_vec;
use serde_json::{Value, json};

use crate::synthetic::{Game, recording, sync};

pub const PROFILE: u32 = 8_908_806;
pub const OPPONENT: u32 = 787_465;

fn zipped(name: &str, contents: &[u8]) -> Vec<u8> {
    let data = compress_to_vec(contents, 6);
    let mut zip = Vec::new();
    zip.extend(0x0403_4B50_u32.to_le_bytes());
    zip.extend([20, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    zip.extend((data.len() as u32).to_le_bytes());
    zip.extend((contents.len() as u32).to_le_bytes());
    zip.extend((name.len() as u16).to_le_bytes());
    zip.extend(0_u16.to_le_bytes());
    zip.extend(name.as_bytes());
    zip.extend(data);
    zip
}

pub fn listed(id: u64, leaderboard: &str) -> Value {
    played(id, leaderboard, "2026-12-05T17:26:47.000Z", None)
}

pub fn played(id: u64, leaderboard: &str, started: &str, won: Option<bool>) -> Value {
    let opponent = json!({ "players": [{ "profileId": OPPONENT, "won": won.map(|won| !won) }] });
    let player = json!({ "players": [{ "profileId": PROFILE, "won": won }] });
    json!({ "matchId": id, "leaderboardId": leaderboard, "started": started, "teams": [opponent, player] })
}

pub struct Server {
    pub list: Result<Vec<u8>, String>,
    pub saved_by: Vec<u32>,
    pub asked: Vec<Request>,
    pub streak: u32,
    pub results: Vec<Value>,
    pub too_many: Option<u64>,
    pub too_many_left: usize,
    pub list_too_many: usize,
    pub name: Option<String>,
}

impl Server {
    pub fn with(matches: Vec<Value>) -> Self {
        let list = json!({ "page": 1, "matches": matches }).to_string().into_bytes();
        Self {
            list: Ok(list),
            saved_by: vec![PROFILE, OPPONENT],
            asked: Vec::new(),
            streak: 0,
            results: Vec::new(),
            too_many: None,
            too_many_left: usize::MAX,
            list_too_many: 0,
            name: None,
        }
    }

    fn recording(&mut self, url: &str) -> Result<Vec<u8>, Failure> {
        let saved = self.saved_by.iter().any(|profile| url.contains(&format!("profileId={profile}&")));
        let id = url.split("gameId=").nth(1).unwrap().split('&').next().unwrap();
        if self.too_many_left > 0 && self.too_many.is_some_and(|too_many| id == too_many.to_string()) {
            self.too_many_left -= 1;
            return Err(Failure::TooMany(None));
        }
        let file = recording(&Game::default(), &[sync(1000)]);
        if saved { Ok(zipped(&format!("AgeIIDE_Replay_{id}.aoe2record"), &file)) } else { Err(Failure::NotFound) }
    }

    pub fn ask(&mut self, request: &Request) -> Result<Vec<u8>, Failure> {
        self.asked.push(request.clone());
        let url = request.url.as_str();
        let empty = json!({ "page": 2, "matches": [] }).to_string().into_bytes();
        let full = json!({ "mpStatList": { "currentWinStreak": self.streak }, "user": { "userName": self.name } });
        let results = json!({ "matchList": self.results, "totalMatches": self.results.len() });
        if self.list_too_many > 0 && url.contains("aoe2companion") {
            self.list_too_many -= 1;
            return Err(Failure::TooMany(None));
        }
        match url {
            _ if url.contains("aoe2companion") && url.contains("page=1&") => self.list.clone().map_err(Failure::Other),
            _ if url.contains("aoe2companion") => Ok(empty),
            _ if url.contains("GetFullStats") => Ok(full.to_string().into_bytes()),
            _ if url.contains("GetMatchList") => Ok(results.to_string().into_bytes()),
            _ => self.recording(url),
        }
    }
}

pub fn downloads(folder: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(folder).join("downloads")
}

pub fn fetched_ids(batch: &Batch) -> Vec<u64> {
    let names = batch.loaded.iter().flatten().map(|held| held.file.trim_end_matches(".aoe2record").to_string());
    let mut ids: Vec<u64> = names.map(|name| name.rsplit('_').next().unwrap().parse().unwrap()).collect();
    ids.sort_unstable();
    ids
}
