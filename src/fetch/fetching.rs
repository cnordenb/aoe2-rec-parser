use std::fmt;
use std::path::Path;

use super::count::FetchCount;
use super::sources::{FetchKind, Match, list_url, matches, recording_url};
use super::streak::player_name;
use super::zip::unzip;
use crate::{Held, LoadError, Progress, Selected, Stage, load_held};

pub type Loaded = Vec<Result<Held, LoadError>>;
pub type Ask<'a> = &'a mut dyn FnMut(&Request) -> Result<Vec<u8>, Failure>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub url: String,
    pub body: Option<String>,
}

impl Request {
    pub fn get(url: String) -> Self {
        Self { url, body: None }
    }

    pub fn post(url: String, body: String) -> Self {
        Self { url, body: Some(body) }
    }
}

#[derive(Debug, Default)]
pub struct Batch {
    pub loaded: Loaded,
    pub warnings: Vec<String>,
    pub unlimited: bool,
    pub selected: Option<crate::Selected>,
    pub streak: Option<Streak>,
}

impl Batch {
    pub fn failed(profile: u32, error: &FetchError) -> Self {
        let selected = Some(Selected { name: None, profile_id: Some(profile) });
        Self { warnings: vec![error.to_string()], selected, ..Self::default() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Streak {
    pub wins: usize,
    pub from: crate::PlayedAt,
    pub to: crate::PlayedAt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetryAt {
    pub at: crate::PlayedAt,
    pub wait: u64,
}

#[derive(Debug)]
pub enum Failure {
    NotFound,
    TooMany(Option<RetryAt>),
    Cancelled,
    Other(String),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NotFound => write!(f, "no player's recording of it could be fetched"),
            Self::TooMany(None) => write!(f, "the server received too many requests (HTTP 429)"),
            Self::TooMany(Some(retry)) => {
                write!(f, "the server received too many requests (HTTP 429) and asked for none before {}", retry.at)
            }
            Self::Cancelled => write!(f, "the fetch was cancelled"),
            Self::Other(why) => write!(f, "{why}"),
        }
    }
}

#[derive(Debug)]
pub enum FetchError {
    List(String),
    Empty(u32, FetchKind),
    NoStreak(u32),
    Streak(String),
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::List(why) => write!(f, "Could not read the match list: {why}"),
            Self::Empty(profile, FetchKind::Any) => write!(f, "Profile ID {profile} has no matches."),
            Self::Empty(profile, FetchKind::Ranked1v1) => {
                write!(f, "Profile ID {profile} has no ranked 1v1 Random Map matches.")
            }
            Self::NoStreak(profile) => write!(
                f,
                "Profile ID {profile} is currently not on a win streak, so fetching by win streak is unavailable."
            ),
            Self::Streak(why) => write!(f, "Could not read the current win streak: {why}"),
        }
    }
}

fn download(game: &Match, ask: Ask) -> Result<Vec<u8>, Failure> {
    let mut failure = Failure::NotFound;
    for &profile in &game.profiles {
        match ask(&Request::get(recording_url(game.id, profile))) {
            Ok(zip) => return Ok(zip),
            Err(Failure::NotFound) => {}
            Err(stop @ (Failure::TooMany(_) | Failure::Cancelled)) => return Err(stop),
            Err(other) => failure = other,
        }
    }
    Err(failure)
}

fn keep(game: &Match, zip: Result<Vec<u8>, Failure>, folder: &Path) -> Result<Held, LoadError> {
    let failed = |why: String| LoadError::new(format!("match {}", game.id), why);
    let zip = zip.map_err(|failure| failed(failure.to_string()))?;
    let (name, contents) = unzip(&zip).map_err(failed)?;
    let path = folder.join(name);
    std::fs::create_dir_all(folder)
        .and_then(|()| std::fs::write(&path, contents))
        .map_err(|e| failed(e.to_string()))?;
    load_held(&path)
}

pub fn fetch(
    profile: u32,
    wanted: (FetchCount, FetchKind),
    folder: &Path,
    ask: Ask,
    report: &mut dyn FnMut(Progress),
) -> Result<Batch, FetchError> {
    report(Progress { stage: Stage::Listing, done: 0, total: 0 });
    let list = ask(&Request::get(list_url(profile, wanted))).map_err(|failure| FetchError::List(failure.to_string()))?;
    let games = matches(&list, profile, wanted).map_err(FetchError::List)?;
    if games.is_empty() {
        return Err(FetchError::Empty(profile, wanted.1));
    }
    let selected = Some(Selected { name: player_name(profile, ask), profile_id: Some(profile) });
    let (loaded, warnings) = fetch_all(&games, folder, ask, report);
    Ok(Batch { loaded, warnings, unlimited: false, selected, streak: None })
}

fn stopped(rest: &[Match], why: &Failure) -> String {
    let ids: Vec<String> = rest.iter().map(|game| game.id.to_string()).collect();
    let ids = ids.join(", ");
    format!("Fetching stopped, as {why}. Not fetched: {ids}.")
}

pub(super) fn fetch_all(
    games: &[Match],
    folder: &Path,
    ask: Ask,
    report: &mut dyn FnMut(Progress),
) -> (Loaded, Vec<String>) {
    let total = games.len();
    report(Progress { stage: Stage::Fetching, done: 0, total });
    let mut loaded = Vec::new();
    for (index, game) in games.iter().enumerate() {
        let zip = download(game, ask);
        if let Err(why @ (Failure::TooMany(_) | Failure::Cancelled)) = &zip {
            return (loaded, vec![stopped(&games[index..], why)]);
        }
        loaded.push(keep(game, zip, folder));
        report(Progress { stage: Stage::Fetching, done: index + 1, total });
    }
    (loaded, Vec::new())
}
