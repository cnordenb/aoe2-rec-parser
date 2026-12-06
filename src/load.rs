use std::cmp::Ordering;
use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{Recording, parse};

pub const MAX_HELD: usize = 50;

#[derive(Debug)]
pub struct LoadError {
    file: String,
    reason: String,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}", self.file, self.reason)
    }
}

impl LoadError {
    pub fn new(file: String, reason: String) -> Self {
        Self { file, reason }
    }
}

pub fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

pub fn load(path: &Path) -> Result<Recording, LoadError> {
    let failed = |reason: String| LoadError { file: file_name(path), reason };
    let bytes = std::fs::read(path).map_err(|error| failed(error.to_string()))?;
    parse(&bytes).map_err(|error| failed(error.to_string()))
}

pub fn load_held(path: &Path) -> Result<Held, LoadError> {
    load(path).map(|recording| Held { file: file_name(path), recording })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub file: String,
    pub recording: Recording,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Replace,
    Add,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Parsing,
    Fetching,
}

impl Stage {
    fn label(self) -> &'static str {
        match self {
            Self::Parsing => "Parsing",
            Self::Fetching => "Fetching",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub stage: Stage,
    pub done: usize,
    pub total: usize,
}

impl fmt::Display for Progress {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {}/{}", self.stage.label(), self.done, self.total)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    DatePlayed,
    Map,
    Length,
    TeamFormat,
    GameType,
    Ranked,
    DropDisconnect,
}

impl Column {
    pub const ALL: [Column; 7] = [
        Self::DatePlayed,
        Self::Map,
        Self::Length,
        Self::TeamFormat,
        Self::GameType,
        Self::Ranked,
        Self::DropDisconnect,
    ];

    pub fn heading(self) -> &'static str {
        match self {
            Self::DatePlayed => "Date played",
            Self::Map => "Map",
            Self::Length => "Length",
            Self::TeamFormat => "Team format",
            Self::GameType => "Game type",
            Self::Ranked => "Ranked",
            Self::DropDisconnect => "Drop/Disconnect",
        }
    }

    pub fn value(self, recording: &Recording) -> String {
        match self {
            Self::DatePlayed => recording.played_at.to_string(),
            Self::Map => crate::shown(recording.settings.map),
            Self::Length => recording.length.to_string(),
            Self::TeamFormat => recording.team_format(),
            Self::GameType => crate::shown(recording.settings.game_type),
            Self::Ranked => String::from(recording.ranked_text()),
            Self::DropDisconnect => String::from(if recording.has_winner() { "No" } else { "Yes" }),
        }
    }

    fn order(self, a: &Recording, b: &Recording) -> Ordering {
        match self {
            Self::DatePlayed => a.played_at.cmp(&b.played_at),
            Self::Length => a.length.cmp(&b.length),
            _ => self.value(a).cmp(&self.value(b)),
        }
    }
}

#[derive(Default)]
pub struct Collection {
    pub recordings: Vec<Held>,
    pub errors: Vec<LoadError>,
    pub skipped: Vec<String>,
    sorted: Option<(Column, bool)>,
}

impl Collection {
    pub fn open(&mut self, paths: &[PathBuf], mode: Mode) {
        let loaded = paths.iter().map(|path| load_held(path)).collect();
        self.accept(loaded, mode);
    }

    pub fn accept(&mut self, loaded: Vec<Result<Held, LoadError>>, mode: Mode) {
        self.errors.clear();
        self.skipped.clear();
        let mut kept = if mode == Mode::Add { self.recordings.clone() } else { Vec::new() };
        let before = kept.len();
        for result in loaded {
            match result {
                Ok(held) if kept.len() < MAX_HELD => kept.push(held),
                Ok(held) => self.skipped.push(held.file),
                Err(error) => self.errors.push(error),
            }
        }
        if kept.len() > before {
            self.recordings = kept;
            self.arrange();
        }
    }

    pub fn clear(&mut self) {
        self.recordings.clear();
    }

    pub fn remove(&mut self, index: usize) {
        if index < self.recordings.len() {
            self.recordings.remove(index);
        }
    }

    pub fn sort(&mut self, column: Column) {
        let ascending = self.sorted != Some((column, true));
        self.sorted = Some((column, ascending));
        self.arrange();
    }

    pub fn sorted(&self) -> Option<(Column, bool)> {
        self.sorted
    }

    fn arrange(&mut self) {
        let Some((column, ascending)) = self.sorted else { return };
        self.recordings.sort_by(|a, b| column.order(&a.recording, &b.recording));
        if !ascending {
            self.recordings.reverse();
        }
    }
}
