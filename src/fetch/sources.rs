use serde::Deserialize;

use crate::MAX_HELD;

const LEADERBOARD: &str = "rm_1v1";
const LIST: &str = "https://data.aoe2companion.com/api/matches";
const RECORDING: &str = "https://api.ageofempires.com/api/GameStats/AgeII/GetMatchReplay/";

#[derive(Debug, PartialEq, Eq)]
pub struct Match {
    pub id: u64,
    pub profiles: Vec<u32>,
}

#[derive(Deserialize)]
struct Page {
    matches: Vec<Listed>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Listed {
    match_id: u64,
    leaderboard_id: Option<String>,
    teams: Vec<Team>,
}

#[derive(Deserialize)]
struct Team {
    players: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    profile_id: Option<u32>,
}

impl Listed {
    fn into_match(self, profile: u32) -> Match {
        let entries = self.teams.into_iter().flat_map(|team| team.players);
        let others = entries.filter_map(|entry| entry.profile_id).filter(|&id| id != profile);
        Match { id: self.match_id, profiles: std::iter::once(profile).chain(others).collect() }
    }
}

pub fn list_url(profile: u32) -> String {
    format!("{LIST}?profile_ids={profile}&leaderboard_ids={LEADERBOARD}&page=1&per_page={MAX_HELD}")
}

pub fn recording_url(id: u64, profile: u32) -> String {
    format!("{RECORDING}?gameId={id}&profileId={profile}&matchId={id}")
}

pub fn matches(json: &[u8], profile: u32) -> Result<Vec<Match>, String> {
    let page: Page = serde_json::from_slice(json).map_err(|error| error.to_string())?;
    let ranked = page.matches.into_iter().filter(|listed| listed.leaderboard_id.as_deref() == Some(LEADERBOARD));
    Ok(ranked.take(MAX_HELD).map(|listed| listed.into_match(profile)).collect())
}
