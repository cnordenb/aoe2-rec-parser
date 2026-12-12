use std::path::Path;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::fetching::Streak;
use super::fetching::{Ask, Batch, FetchError, Request, Tell, Told, fetch_all, shown};
use super::sources::{FetchKind, Match, Played, page_of, stats_request, streak_list_url};
use crate::format::unix_seconds;
use crate::{PlayedAt, Progress, Selected, Stage};

const MOST_PAGES: u32 = 100;

#[derive(Deserialize)]
struct Full {
    #[serde(rename = "mpStatList")]
    stats: Option<Stats>,
    user: Option<User>,
}

#[derive(Deserialize)]
struct User {
    #[serde(rename = "userName")]
    name: Option<String>,
}

impl Full {
    fn streak(&self) -> usize {
        self.stats.as_ref().map_or(0, |stats| stats.streak)
    }

    fn name(self) -> Option<String> {
        self.user.and_then(|user| user.name).filter(|name| !name.is_empty())
    }
}

#[derive(Deserialize)]
struct Stats {
    #[serde(rename = "currentWinStreak")]
    streak: usize,
}

#[derive(Deserialize)]
struct Results {
    #[serde(rename = "matchList")]
    matches: Vec<Outcome>,
}

#[derive(Deserialize)]
struct Outcome {
    #[serde(rename = "dateTime")]
    date: String,
    #[serde(rename = "winLoss")]
    result: String,
}

fn us_seconds(text: &str) -> Option<i64> {
    let numbers: Vec<i64> = text.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect();
    let [month, day, year, hour, minute, second] = numbers[..] else { return None };
    let hour = hour % 12 + if text.ends_with("PM") { 12 } else { 0 };
    Some(unix_seconds(year, month, day, [hour, minute, second]))
}

fn ask_for<T: DeserializeOwned>(ask: Ask, request: Request) -> Result<T, FetchError> {
    let bytes = ask(&request).map_err(|failure| FetchError::Streak(failure.to_string()))?;
    serde_json::from_slice(&bytes).map_err(|error| FetchError::Streak(error.to_string()))
}

pub(super) fn player_name(profile: u32, ask: Ask) -> Option<String> {
    ask_for::<Full>(ask, stats_request(profile, "GetFullStats")).ok()?.name()
}

fn span(profile: u32, streak: usize, ask: Ask) -> Result<(i64, i64), FetchError> {
    let results: Results = ask_for(ask, stats_request(profile, "GetMatchList"))?;
    let wins = results.matches.iter().filter(|outcome| outcome.result == "Win");
    let mut times: Vec<i64> = wins.filter_map(|outcome| us_seconds(&outcome.date)).collect();
    times.sort_unstable_by(|a, b| b.cmp(a));
    match times.get(streak - 1) {
        Some(&oldest) => Ok((oldest, times[0])),
        None => Err(FetchError::Streak(format!("ageofempires.com lists only {} of its {streak} wins", times.len()))),
    }
}

fn played_within((oldest, newest): (i64, i64), profile: u32, ask: Ask) -> Result<Vec<Played>, FetchError> {
    let mut kept = Vec::new();
    for page in 1..=MOST_PAGES {
        let bytes = ask(&Request::get(streak_list_url(profile, page))).map_err(|f| FetchError::List(f.to_string()))?;
        let played = page_of(&bytes, profile).map_err(FetchError::List)?;
        let done = played.is_empty() || played.iter().any(|game| game.started.is_some_and(|t| t < oldest));
        kept.extend(played.into_iter().filter(|game| game.started.is_some_and(|t| (oldest..=newest).contains(&t))));
        if done {
            break;
        }
    }
    Ok(kept)
}

fn warning(game: &Played) -> String {
    let id = game.game.id;
    format!("Match {id} was lost within the current win streak; please check the win streak on ageofempires.com.")
}

pub fn fetch_streak(
    profile: u32,
    folder: &Path,
    ask: Ask,
    tell: Tell,
) -> Result<Batch, FetchError> {
    tell(Told::Progress(Progress { stage: Stage::ReadingStreak, done: 0, total: 0 }));
    let full: Full = ask_for(ask, stats_request(profile, "GetFullStats"))?;
    let streak = full.streak();
    let player = Selected { name: full.name(), profile_id: Some(profile) };
    if streak == 0 {
        return Err(FetchError::NoStreak(profile));
    }
    let bounds = span(profile, streak, ask)?;
    let played = played_within(bounds, profile, ask)?;
    if played.is_empty() {
        return Err(FetchError::Empty(profile, FetchKind::Ranked1v1));
    }
    let mut warnings: Vec<String> = played.iter().filter(|game| game.lost).map(warning).collect();
    let games: Vec<Match> = played.into_iter().map(|game| game.game).collect();
    let (loaded, stopped) = fetch_all(&games, folder, ask, &mut |held| tell(shown(held, &player, true)));
    warnings.extend(stopped);
    let selected = Some(player);
    let (from, to) = (PlayedAt::from_unix(bounds.0 as u32), PlayedAt::from_unix(bounds.1 as u32));
    Ok(Batch { loaded, warnings, unlimited: true, selected, streak: Some(Streak { wins: streak, from, to }) })
}
