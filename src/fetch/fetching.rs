use std::fmt;
use std::path::Path;

use super::sources::{Match, list_url, matches, recording_url};
use super::zip::unzip;
use crate::{Held, LoadError, Progress, Stage, load_held};

pub type Loaded = Vec<Result<Held, LoadError>>;
type Get<'a> = &'a mut dyn FnMut(&str) -> Result<Vec<u8>, Failure>;

#[derive(Debug)]
pub enum Failure {
    NotFound,
    Other(String),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NotFound => write!(f, "no player's recording of it could be fetched"),
            Self::Other(why) => write!(f, "{why}"),
        }
    }
}

#[derive(Debug)]
pub enum FetchError {
    List(String),
    Empty(u32),
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::List(why) => write!(f, "Could not read the match list: {why}"),
            Self::Empty(profile) => write!(f, "Profile ID {profile} has no ranked 1v1 Random Map matches."),
        }
    }
}

fn download(game: &Match, get: Get) -> Result<Vec<u8>, Failure> {
    let mut failure = Failure::NotFound;
    for &profile in &game.profiles {
        match get(&recording_url(game.id, profile)) {
            Ok(zip) => return Ok(zip),
            Err(Failure::NotFound) => {}
            Err(other) => failure = other,
        }
    }
    Err(failure)
}

fn fetch_match(game: &Match, folder: &Path, get: Get) -> Result<Held, LoadError> {
    let failed = |why: String| LoadError::new(format!("match {}", game.id), why);
    let zip = download(game, get).map_err(|failure| failed(failure.to_string()))?;
    let (name, contents) = unzip(&zip).map_err(failed)?;
    let path = folder.join(name);
    std::fs::create_dir_all(folder)
        .and_then(|()| std::fs::write(&path, contents))
        .map_err(|e| failed(e.to_string()))?;
    load_held(&path)
}

pub fn fetch(profile: u32, folder: &Path, get: Get, report: &mut dyn FnMut(Progress)) -> Result<Loaded, FetchError> {
    let list = get(&list_url(profile)).map_err(|failure| FetchError::List(failure.to_string()))?;
    let games = matches(&list, profile).map_err(FetchError::List)?;
    if games.is_empty() {
        return Err(FetchError::Empty(profile));
    }
    let total = games.len();
    report(Progress { stage: Stage::Fetching, done: 0, total });
    let each = games.iter().enumerate().map(|(index, game)| {
        let held = fetch_match(game, folder, get);
        report(Progress { stage: Stage::Fetching, done: index + 1, total });
        held
    });
    Ok(each.collect())
}
