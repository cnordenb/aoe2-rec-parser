use std::path::Path;

use serde::Deserialize;

use crate::fetch::fetching::{Ask, Failure, Request};
use crate::{Held, LoadError, Outcome, Recording, load_held};

const DETAIL: &str = "https://api.ageofempires.com/api/GameStats/AgeII/GetMatchDetail";
const RECORDED: (&str, &str) = ("AgeIIDE_Replay_", ".aoe2record");

#[derive(Deserialize)]
struct Detail {
    #[serde(rename = "playerList")]
    players: Option<Vec<Listed>>,
}

#[derive(Deserialize)]
struct Listed {
    #[serde(rename = "userId")]
    profile: Option<String>,
    #[serde(rename = "winLoss")]
    result: Option<String>,
}

impl Listed {
    fn outcome(&self) -> Option<(u32, Outcome)> {
        let outcome = match self.result.as_deref()? {
            "Win" => Outcome::Won,
            "Loss" => Outcome::Lost,
            _ => return None,
        };
        Some((self.profile.as_ref()?.parse().ok()?, outcome))
    }
}

pub fn match_id(file: &str) -> Option<u64> {
    file.strip_prefix(RECORDED.0)?.strip_suffix(RECORDED.1)?.parse().ok()
}

fn request(id: u64, profile: u32) -> Request {
    let body = serde_json::json!({ "profileId": profile, "matchId": id, "gameId": id, "game": "age" });
    Request::post(String::from(DETAIL), body.to_string())
}

fn results(json: &[u8]) -> Vec<(u32, Outcome)> {
    let listed = serde_json::from_slice::<Detail>(json).ok().and_then(|detail| detail.players);
    listed.unwrap_or_default().iter().filter_map(Listed::outcome).collect()
}

pub(super) fn asker(recording: &Recording) -> Option<u32> {
    recording.players.iter().filter(|player| !player.ai).find_map(|player| player.profile_id)
}

fn dropped(answer: &Result<Vec<u8>, Failure>, results: &[(u32, Outcome)]) -> Option<bool> {
    match answer {
        Err(Failure::NoContent) => Some(true),
        Ok(_) if !results.is_empty() => Some(false),
        _ => None,
    }
}

pub fn decide_by_site(recording: &mut Recording, id: u64, ask: Ask) {
    let Some(profile) = asker(recording) else { return };
    let answer = ask(&request(id, profile));
    let results = answer.as_ref().map_or_else(|_| Vec::new(), |json| results(json));
    recording.dropped = dropped(&answer, &results);
    for player in &mut recording.players {
        let found = results.iter().find(|(profile, _)| player.profile_id == Some(*profile));
        player.outcome = found.map(|(_, outcome)| *outcome).or(player.outcome);
    }
}

pub fn load_decided(path: &Path, ask: Ask) -> Result<Held, LoadError> {
    let mut held = load_held(path)?;
    if let Some(id) = match_id(&held.file) {
        decide_by_site(&mut held.recording, id, ask);
    }
    Ok(held)
}
