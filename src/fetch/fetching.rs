use std::fmt;
use std::path::Path;

use super::count::FetchCount;
use super::results::match_result::decide_by_site;
use super::sources::{FetchKind, Match, list_url, matches, recording_url};
use super::streak::player_name;
use super::zip::unzip;
use crate::{Held, LoadError, Progress, Selected, Stage, load_held};

pub type Loaded = Vec<Result<Held, LoadError>>;
pub type Ask<'a> = &'a mut dyn FnMut(&Request) -> Result<Vec<u8>, Failure>;
pub type Tell<'a> = &'a mut dyn FnMut(Told);

#[derive(Clone, Debug, PartialEq)]
pub struct Arrived {
    pub held: Held,
    pub player: Selected,
    pub unlimited: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Told {
    Progress(Progress),
    Before(usize),
    Fetched(Box<Arrived>),
}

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
    NoContent,
    TooMany(Option<RetryAt>),
    Cancelled,
    Other(String),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NotFound => write!(f, "no player's recording of it could be fetched"),
            Self::NoContent => write!(f, "the server answered with no content (HTTP 204)"),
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

fn keep(game: &Match, zip: Result<Vec<u8>, Failure>, folder: &Path, ask: Ask) -> Result<Held, LoadError> {
    let failed = |why: String| LoadError::new(format!("match {}", game.id), why);
    let zip = zip.map_err(|failure| failed(failure.to_string()))?;
    let (name, contents) = unzip(&zip).map_err(failed)?;
    let path = folder.join(name);
    std::fs::create_dir_all(folder)
        .and_then(|()| std::fs::write(&path, contents))
        .map_err(|e| failed(e.to_string()))?;
    let mut held = load_held(&path)?;
    decide_by_site(&mut held.recording, game.id, ask);
    Ok(held)
}

pub fn fetch(
    profile: u32,
    wanted: (FetchCount, FetchKind),
    folder: &Path,
    ask: Ask,
    tell: Tell,
) -> Result<Batch, FetchError> {
    tell(Told::Progress(Progress { stage: Stage::Listing, done: 0, total: 0 }));
    let list = ask(&Request::get(list_url(profile, wanted))).map_err(|failure| FetchError::List(failure.to_string()))?;
    let games = matches(&list, profile, wanted).map_err(FetchError::List)?;
    if games.is_empty() {
        return Err(FetchError::Empty(profile, wanted.1));
    }
    let player = Selected { name: player_name(profile, ask), profile_id: Some(profile) };
    let (loaded, warnings) = fetch_all(&games, folder, ask, &mut |held| tell(shown(held, &player, false)));
    Ok(Batch { loaded, warnings, unlimited: false, selected: Some(player), streak: None })
}

fn stopped(rest: &[Match], why: &Failure) -> String {
    let ids: Vec<String> = rest.iter().map(|game| game.id.to_string()).collect();
    let ids = ids.join(", ");
    format!("Fetching stopped, as {why}. Not fetched: {ids}.")
}

pub(super) enum Step<'a> {
    Progress(Progress),
    Before(usize),
    Fetched(&'a Held),
}

pub(super) fn shown(step: Step, player: &Selected, unlimited: bool) -> Told {
    match step {
        Step::Progress(progress) => Told::Progress(progress),
        Step::Before(index) => Told::Before(index),
        Step::Fetched(held) => {
            Told::Fetched(Box::new(Arrived { held: held.clone(), player: player.clone(), unlimited }))
        }
    }
}

pub(super) fn fetch_all(games: &[Match], folder: &Path, ask: Ask, tell: &mut dyn FnMut(Step)) -> (Loaded, Vec<String>) {
    let total = games.len();
    tell(Step::Progress(Progress { stage: Stage::Fetching, done: 0, total }));
    let mut loaded = Vec::new();
    for (index, game) in games.iter().enumerate() {
        tell(Step::Before(index));
        let zip = download(game, ask);
        if let Err(why @ (Failure::TooMany(_) | Failure::Cancelled)) = &zip {
            return (loaded, vec![stopped(&games[index..], why)]);
        }
        let kept = keep(game, zip, folder, ask);
        kept.iter().for_each(|held| tell(Step::Fetched(held)));
        loaded.push(kept);
        tell(Step::Progress(Progress { stage: Stage::Fetching, done: index + 1, total }));
    }
    (loaded, Vec::new())
}
