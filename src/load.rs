use std::cmp::Ordering;
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::{Recording, parse};

pub const MAX_HELD: usize = 500;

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
    load(path).map(|recording| Held { file: file_name(path), path: path.to_path_buf(), recording, ticked: false })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub file: String,
    pub path: PathBuf,
    pub recording: Recording,
    pub ticked: bool,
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
    Listing,
    ReadingStreak,
    Fetching,
    Retrying(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub stage: Stage,
    pub done: usize,
    pub total: usize,
}

impl fmt::Display for Progress {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (done, total) = (self.done, self.total);
        match self.stage {
            Stage::Parsing => write!(f, "Parsing {done}/{total}"),
            Stage::Listing => f.write_str("Reading the match list..."),
            Stage::ReadingStreak => f.write_str("Reading the win streak..."),
            Stage::Fetching => write!(f, "Fetching {done}/{total}"),
            Stage::Retrying(left) => write!(f, "Retrying in {left} seconds..."),
        }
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
    pub selected: Option<usize>,
    pub player: Option<crate::Selected>,
    pub streaks: std::collections::HashMap<u32, crate::Streak>,
}

impl Collection {
    pub fn open(&mut self, paths: &[PathBuf], mode: Mode) {
        let loaded = paths.iter().map(|path| load_held(path)).collect();
        self.accept(loaded, mode);
    }

    pub fn accept(&mut self, loaded: Vec<Result<Held, LoadError>>, mode: Mode) {
        self.accept_up_to(loaded, mode, MAX_HELD);
    }

    fn accept_up_to(&mut self, loaded: Vec<Result<Held, LoadError>>, mode: Mode, limit: usize) {
        self.errors.clear();
        self.skipped.clear();
        self.player = None;
        let mut kept = if mode == Mode::Add { self.recordings.clone() } else { Vec::new() };
        let before = kept.len();
        for result in loaded {
            match result {
                Ok(held) if kept.len() < limit => kept.push(held),
                Ok(held) => self.skipped.push(held.file),
                Err(error) => self.errors.push(error),
            }
        }
        if kept.len() > before {
            self.recordings = kept;
            self.arrange();
        }
    }

    pub fn footer(&self) -> String {
        match self.recordings.len() {
            1 => String::from("1 match"),
            count => format!("{count} matches"),
        }
    }

    pub fn toggle(&mut self, index: usize) {
        if let Some(held) = self.recordings.get_mut(index) {
            held.ticked = !held.ticked;
        }
    }

    pub fn remove_ticked(&mut self) {
        self.recordings.retain(|held| !held.ticked);
    }

    pub fn any_ticked(&self) -> bool {
        self.recordings.iter().any(|held| held.ticked)
    }

    pub fn take(&mut self, batch: crate::Batch, mode: Mode) {
        let limit = if batch.unlimited { usize::MAX } else { MAX_HELD };
        self.accept_up_to(batch.loaded, mode, limit);
        self.selected = None;
        let profile = batch.selected.as_ref().and_then(|selected| selected.profile_id);
        if let (Some(profile), Some(streak)) = (profile, batch.streak) {
            self.streaks.insert(profile, streak);
        }
        self.player = batch.selected;
    }

    pub fn start_fetch(&mut self) {
        self.player = None;
    }

    pub fn select(&mut self, index: usize) {
        self.selected = Some(index);
    }

    pub fn pick(&mut self, player: crate::Selected) {
        self.player = Some(player);
    }

    pub fn has_messages(&self) -> bool {
        !self.errors.is_empty() || !self.skipped.is_empty()
    }

    pub fn dismiss(&mut self) {
        self.errors.clear();
        self.skipped.clear();
    }

    pub fn clear(&mut self) {
        self.recordings.clear();
        self.selected = None;
        self.player = None;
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

fn newest(folder: &Path) -> Option<SystemTime> {
    let entries = std::fs::read_dir(folder).ok()?.flatten();
    entries.filter_map(|entry| entry.metadata().ok()?.modified().ok()).max()
}

pub fn savegame_folder(home: &Path) -> Option<PathBuf> {
    let accounts = std::fs::read_dir(home.join("Games").join("Age of Empires 2 DE")).ok()?.flatten();
    let folders = accounts.map(|account| account.path().join("savegame")).filter(|folder| folder.is_dir());
    folders.max_by_key(|folder| newest(folder))
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SaveIn {
    Local,
    #[default]
    Downloads,
    Custom(PathBuf),
}

impl SaveIn {
    pub fn folder(&self, downloads: &Path, home: &Path) -> Result<PathBuf, String> {
        match self {
            Self::Local => savegame_folder(home).ok_or_else(|| String::from("savegame folder cannot be found")),
            Self::Downloads => Ok(downloads.to_path_buf()),
            Self::Custom(folder) => Ok(folder.clone()),
        }
    }
}
