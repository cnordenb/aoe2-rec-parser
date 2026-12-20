use serde::{Deserialize, Deserializer, Serialize};

use super::count::FetchCount;
use super::fetching::Request;
use crate::format::unix_seconds;

const LEADERBOARD: &str = "rm_1v1";
const COMPANION: &str = "https://data.aoe2companion.com/api";
const GAME_STATS: &str = "https://api.ageofempires.com/api/GameStats/AgeII";
const RANKED_1V1: u32 = 3;
const PAGE: u32 = 100;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FetchKind {
    Any,
    #[default]
    Ranked1v1,
}

impl FetchKind {
    fn leaderboard(self) -> Option<&'static str> {
        match self {
            Self::Any => None,
            Self::Ranked1v1 => Some(LEADERBOARD),
        }
    }

    fn keeps(self, listed: &Listed) -> bool {
        self.leaderboard().is_none_or(|board| listed.leaderboard_id.as_deref() == Some(board))
    }
}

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
    started: Option<String>,
    teams: Vec<Team>,
}

pub struct Played {
    pub game: Match,
    pub started: Option<i64>,
    pub lost: bool,
}

#[derive(Deserialize)]
struct Team {
    players: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    #[serde(default, deserialize_with = "real_profile")]
    profile_id: Option<u32>,
    won: Option<bool>,
}

fn real_profile<'de, D: Deserializer<'de>>(json: D) -> Result<Option<u32>, D::Error> {
    Ok(Option::<i64>::deserialize(json)?.and_then(|id| u32::try_from(id).ok()))
}

fn iso_seconds(text: &str) -> Option<i64> {
    let numbers: Vec<i64> = text.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect();
    let [year, month, day, hour, minute, second, ..] = numbers[..] else { return None };
    Some(unix_seconds(year, month, day, [hour, minute, second]))
}

impl Listed {
    fn into_played(self, profile: u32) -> Played {
        let entries = self.teams.iter().flat_map(|team| &team.players);
        let lost = entries.filter(|entry| entry.profile_id == Some(profile)).any(|entry| entry.won == Some(false));
        let started = self.started.as_deref().and_then(iso_seconds);
        Played { game: self.into_match(profile), started, lost }
    }

    fn into_match(self, profile: u32) -> Match {
        let entries = self.teams.into_iter().flat_map(|team| team.players);
        let others = entries.filter_map(|entry| entry.profile_id).filter(|&id| id != profile);
        Match { id: self.match_id, profiles: std::iter::once(profile).chain(others).collect() }
    }
}

pub fn list_url(profile: u32, (count, kind): (FetchCount, FetchKind)) -> String {
    let board = kind.leaderboard().map_or_else(String::new, |board| format!("&leaderboard_ids={board}"));
    let count = count.get();
    format!("{COMPANION}/matches?profile_ids={profile}{board}&page=1&per_page={count}")
}

pub fn profile_url(profile: u32) -> String {
    format!("{COMPANION}/profiles/{profile}")
}

pub fn account_url(steam: &str) -> String {
    format!("{COMPANION}/profiles?steam_id={steam}")
}

pub fn recording_url(id: u64, profile: u32) -> String {
    format!("{GAME_STATS}/GetMatchReplay/?gameId={id}&profileId={profile}&matchId={id}")
}

pub fn matches(json: &[u8], profile: u32, (count, kind): (FetchCount, FetchKind)) -> Result<Vec<Match>, String> {
    let page: Page = serde_json::from_slice(json).map_err(|error| error.to_string())?;
    let kept = page.matches.into_iter().filter(|listed| kind.keeps(listed));
    Ok(kept.take(count.get() as usize).map(|listed| listed.into_match(profile)).collect())
}

pub fn streak_list_url(profile: u32, page: u32) -> String {
    format!("{COMPANION}/matches?profile_ids={profile}&leaderboard_ids={LEADERBOARD}&page={page}&per_page={PAGE}")
}

pub fn stats_request(profile: u32, what: &str) -> Request {
    let body = serde_json::json!({
        "profileId": profile, "matchType": RANKED_1V1, "game": "age", "sortColumn": "dateTime",
        "sortDirection": "DESC", "page": 1, "recordCount": PAGE,
    });
    Request::post(format!("{GAME_STATS}/{what}"), body.to_string())
}

pub fn page_of(json: &[u8], profile: u32) -> Result<Vec<Played>, String> {
    let page: Page = serde_json::from_slice(json).map_err(|error| error.to_string())?;
    let ranked = page.matches.into_iter().filter(|listed| FetchKind::Ranked1v1.keeps(listed));
    Ok(ranked.map(|listed| listed.into_played(profile)).collect())
}
