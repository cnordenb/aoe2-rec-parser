#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::path::PathBuf;

use aoe2_rec_parser::{Failure, FetchError, Loaded, Progress, Stage, fetch};
use miniz_oxide::deflate::compress_to_vec;
use serde_json::{Value, json};
use synthetic::{Game, recording, sync};

const PROFILE: u32 = 8_908_806;
const OPPONENT: u32 = 787_465;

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

fn listed(id: u64, leaderboard: &str) -> Value {
    let player = |profile: u32| json!({ "players": [{ "profileId": profile, "won": null }] });
    json!({ "matchId": id, "leaderboardId": leaderboard, "teams": [player(OPPONENT), player(PROFILE)] })
}

struct Server {
    list: Result<Vec<u8>, String>,
    saved_by: Vec<u32>,
    asked: Vec<String>,
}

impl Server {
    fn with(matches: Vec<Value>) -> Self {
        let list = json!({ "page": 1, "matches": matches }).to_string().into_bytes();
        Self { list: Ok(list), saved_by: vec![PROFILE, OPPONENT], asked: Vec::new() }
    }

    fn get(&mut self, url: &str) -> Result<Vec<u8>, Failure> {
        self.asked.push(url.to_string());
        if url.contains("aoe2companion") {
            return self.list.clone().map_err(Failure::Other);
        }
        let saved = self.saved_by.iter().any(|profile| url.contains(&format!("profileId={profile}&")));
        let id = url.split("gameId=").nth(1).unwrap().split('&').next().unwrap();
        let file = recording(&Game::default(), &[sync(1000)]);
        if saved { Ok(zipped(&format!("AgeIIDE_Replay_{id}.aoe2record"), &file)) } else { Err(Failure::NotFound) }
    }

    fn fetch(&mut self, folder: &str) -> Result<Loaded, FetchError> {
        fetch(PROFILE, &downloads(folder), &mut |url| self.get(url), &mut |_| {})
    }
}

fn downloads(folder: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(folder).join("downloads")
}

fn one(id: u64) -> Server {
    Server::with(vec![listed(id, "rm_1v1")])
}

#[test]
fn test_79_the_match_list_is_asked_for_the_ranked_1v1_random_map_matches_of_the_profile_id() {
    let mut server = one(1);
    server.fetch("asked").unwrap();
    let expected =
        "https://data.aoe2companion.com/api/matches?profile_ids=8908806&leaderboard_ids=rm_1v1&page=1&per_page=50";
    assert_eq!(server.asked[0], expected);
}

#[test]
fn test_80_the_latest_50_matches_are_fetched() {
    let mut server = Server::with((1..=60).map(|id| listed(id, "rm_1v1")).collect());
    assert_eq!(server.fetch("latest").unwrap().len(), 50);
}

#[test]
fn test_81_matches_of_other_leaderboards_are_left_out() {
    let mut server = Server::with(vec![listed(1, "ew_1v1"), listed(2, "rm_1v1"), listed(3, "dm_1v1")]);
    assert_eq!(server.fetch("leaderboards").unwrap().len(), 1);
}

#[test]
fn test_82_matches_with_no_recorded_winner_are_fetched() {
    let loaded = one(1).fetch("no_winner").unwrap();
    assert!(!loaded[0].as_ref().unwrap().recording.has_winner());
}

#[test]
fn test_83_another_players_recording_is_fetched_when_the_players_own_is_missing() {
    let mut server = one(1);
    server.saved_by = vec![OPPONENT];
    assert!(server.fetch("other_copy").unwrap()[0].is_ok());
}

#[test]
fn test_84_a_match_with_no_recording_is_named() {
    let mut server = one(525_737_328);
    server.saved_by = Vec::new();
    let error = server.fetch("missing").unwrap().remove(0).unwrap_err();
    assert_eq!(error.to_string(), "match 525737328: no player's recording of it could be fetched");
}

#[test]
fn test_85_fetching_shows_its_progress() {
    assert_eq!(Progress { stage: Stage::Fetching, done: 3, total: 50 }.to_string(), "Fetching 3/50");
}

#[test]
fn test_86_an_unreadable_match_list_says_why() {
    let mut server = one(1);
    server.list = Err(String::from("timed out"));
    assert_eq!(server.fetch("unreadable").unwrap_err().to_string(), "Could not read the match list: timed out");
}

#[test]
fn test_87_an_empty_match_list_says_so() {
    let error = Server::with(Vec::new()).fetch("empty").unwrap_err();
    assert_eq!(error.to_string(), "Profile ID 8908806 has no ranked 1v1 Random Map matches.");
}

#[test]
fn test_88_each_recording_fetched_is_saved_in_the_downloads_folder() {
    one(7).fetch("saved").unwrap();
    assert!(downloads("saved").join("AgeIIDE_Replay_7.aoe2record").is_file());
}
