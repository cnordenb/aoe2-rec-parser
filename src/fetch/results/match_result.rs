use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::fetch::fetching::{Ask, Failure, Request};
use crate::{Collection, Held, Outcome, Recording};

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query {
    pub path: PathBuf,
    pub id: u64,
    pub profile: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    dropped: Option<bool>,
    results: Vec<(u32, Outcome)>,
}

impl Query {
    pub fn ask(&self, ask: Ask) -> Result<Verdict, Failure> {
        let answer = ask(&request(self.id, self.profile));
        if let Err(stop @ (Failure::TooMany(_) | Failure::Cancelled)) = answer {
            return Err(stop);
        }
        let results = answer.as_ref().map_or_else(|_| Vec::new(), |json| results(json));
        Ok(Verdict { dropped: dropped(&answer, &results), results })
    }
}

impl Held {
    pub fn query(&self) -> Option<Query> {
        let (id, profile) = (self.recording.match_id?, asker(&self.recording)?);
        Some(Query { path: self.path.clone(), id, profile })
    }

    pub fn await_site(&mut self) {
        self.recording.awaited = self.query().is_some();
    }
}

impl Recording {
    pub fn unsettled(&self) -> bool {
        self.dropped.is_none() || (self.dropped == Some(false) && !self.has_winner())
    }

    pub fn answer(&mut self, verdict: &Verdict) {
        self.awaited = false;
        self.dropped = verdict.dropped;
        if self.has_winner() {
            return;
        }
        for player in &mut self.players {
            let found = verdict.results.iter().find(|(profile, _)| player.profile_id == Some(*profile));
            player.outcome = found.map(|(_, outcome)| *outcome).or(player.outcome);
        }
        let won = self.players.iter().filter(|player| player.outcome == Some(Outcome::Won));
        self.recorded_winner = won.map(|player| player.number).collect();
    }
}

impl Collection {
    pub fn due(&self) -> Vec<Query> {
        self.recordings.iter().filter(|held| held.recording.awaited).filter_map(Held::query).collect()
    }

    pub fn answered(&mut self, path: &Path, verdict: &Verdict) {
        let asked = self.recordings.iter_mut().filter(|held| held.path == path);
        asked.for_each(|held| held.recording.answer(verdict));
    }

    pub fn check_drops(&mut self) {
        let unsettled = self.recordings.iter_mut().filter(|held| held.recording.unsettled());
        unsettled.for_each(Held::await_site);
    }

    pub fn await_batch(&mut self, paths: &[PathBuf]) {
        let loaded = self.recordings.iter_mut().filter(|held| paths.contains(&held.path));
        loaded.for_each(Held::await_site);
    }

    pub fn awaits(&self) -> bool {
        self.recordings.iter().any(|held| held.recording.awaited)
    }

    pub fn release(&mut self) {
        self.recordings.iter_mut().for_each(|held| held.recording.awaited = false);
    }
}

fn dropped(answer: &Result<Vec<u8>, Failure>, results: &[(u32, Outcome)]) -> Option<bool> {
    match answer {
        Err(Failure::NoContent) => Some(true),
        Ok(_) if !results.is_empty() => Some(false),
        _ => None,
    }
}
