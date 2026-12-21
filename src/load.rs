use std::cmp::Ordering;
use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::fetch::results::match_result::match_id;
use crate::table::columns::Column;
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
    let (file, path) = (file_name(path), path.to_path_buf());
    let recording = Recording { match_id: match_id(&file), ..load(&path)? };
    Ok(Held { file, path, recording, ticked: false, quoted: Vec::new() })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub file: String,
    pub path: PathBuf,
    pub recording: Recording,
    pub ticked: bool,
    pub quoted: Vec<usize>,
}

impl Recording {
    fn named(&self) -> Vec<(Option<u32>, &str)> {
        let mut named: Vec<_> = self.players.iter().map(|player| (player.profile_id, player.name.as_str())).collect();
        named.sort_unstable();
        named
    }

    pub fn duplicates(&self, other: &Recording) -> bool {
        let dated = self.played_at.unix().is_some() && self.played_at == other.played_at;
        dated && self.named() == other.named()
    }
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
    MatchData,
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
            Stage::Fetching => write!(f, "Fetching recs... ({done}/{total})"),
            Stage::MatchData => write!(f, "Fetching match data... ({done}/{total})"),
        }
    }
}

#[derive(Default)]
enum Arrival {
    #[default]
    Idle,
    Awaited(Mode),
    Shown,
}

#[derive(Default)]
pub struct Collection {
    pub recordings: Vec<Held>,
    pub errors: Vec<LoadError>,
    pub skipped: Vec<String>,
    sorted: Option<(Column, bool)>,
    arrival: Arrival,
    pub selected: Option<usize>,
    pub search: String,
    pub length: crate::LengthFilter,
    pub player: Option<crate::Selected>,
    pub streaks: std::collections::HashMap<u32, crate::Streak>,
    pub single: bool,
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
        self.start_fetch(mode);
        for result in loaded {
            match result {
                Ok(held) => self.place(held, None, limit),
                Err(error) => self.errors.push(error),
            }
        }
        self.arrival = Arrival::Idle;
    }

    pub fn start_fetch(&mut self, mode: Mode) {
        self.errors.clear();
        self.skipped.clear();
        self.player = None;
        self.arrival = Arrival::Awaited(mode);
    }

    pub fn arrive(&mut self, arrived: crate::Arrived) {
        let limit = if arrived.unlimited { usize::MAX } else { MAX_HELD };
        self.place(arrived.held, Some(arrived.player), limit);
    }

    fn place(&mut self, held: Held, player: Option<crate::Selected>, limit: usize) {
        if let Arrival::Awaited(mode) = std::mem::replace(&mut self.arrival, Arrival::Shown) {
            self.begin(mode, player);
        }
        let twin = |other: &Held| self.single && other.recording.duplicates(&held.recording);
        if let Some(at) = self.recordings.iter().position(twin) {
            self.recordings[at] = held;
        } else if self.recordings.len() < limit {
            self.insert(held);
        } else {
            self.skipped.push(held.file);
        }
    }

    fn begin(&mut self, mode: Mode, player: Option<crate::Selected>) {
        if mode == Mode::Replace {
            self.recordings.clear();
            self.selected = None;
        }
        self.player = player;
    }

    fn insert(&mut self, held: Held) {
        let at = self.sorted.map_or(self.recordings.len(), |(column, ascending)| {
            let after = if ascending { Ordering::Greater } else { Ordering::Less };
            let order = |other: &Held| column.order(&other.recording, &held.recording, self.player.as_ref());
            self.recordings.partition_point(|other| order(other) != after)
        });
        self.selected = self.selected.map(|index| index + usize::from(index >= at));
        self.recordings.insert(at, held);
    }

    pub fn footer(&self) -> String {
        let held = self.recordings.len();
        let unit = if held == 1 { "match" } else { "matches" };
        if self.searching() { format!("{}/{held} {unit}", self.shown().len()) } else { format!("{held} {unit}") }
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
        let whole = matches!(self.arrival, Arrival::Idle);
        if whole {
            self.start_fetch(mode);
            self.selected = None;
        }
        for result in batch.loaded {
            match result {
                Ok(held) if whole => self.place(held, batch.selected.clone(), limit),
                Ok(_) => {}
                Err(error) => self.errors.push(error),
            }
        }
        let profile = batch.selected.as_ref().and_then(|selected| selected.profile_id);
        if let (Some(profile), Some(streak)) = (profile, batch.streak) {
            self.streaks.insert(profile, streak);
        }
        if let Arrival::Awaited(_) = std::mem::take(&mut self.arrival) {
            self.player = batch.selected;
        }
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
        let player = self.player.as_ref();
        self.recordings.sort_by(|a, b| column.order(&a.recording, &b.recording, player));
        if !ascending {
            self.recordings.reverse();
        }
    }
}

fn newest(folder: &Path) -> Option<SystemTime> {
    let entries = std::fs::read_dir(folder).ok()?.flatten();
    entries.filter_map(|entry| entry.metadata().ok()?.modified().ok()).max()
}

fn savegames(home: &Path) -> Vec<PathBuf> {
    let accounts = std::fs::read_dir(home.join("Games").join("Age of Empires 2 DE"));
    let folders = accounts.into_iter().flatten().flatten().map(|account| account.path().join("savegame"));
    folders.filter(|folder| folder.is_dir()).collect()
}

pub fn savegame_folder(home: &Path) -> Option<PathBuf> {
    savegames(home).into_iter().max_by_key(|folder| newest(folder))
}

pub fn accounts(home: &Path) -> Vec<String> {
    let named = |folder: PathBuf| folder.parent().map(file_name);
    let mut accounts: Vec<String> = savegames(home).into_iter().filter_map(named).collect();
    accounts.sort();
    accounts
}

pub fn savegame_of(home: &Path, account: Option<&str>) -> Option<PathBuf> {
    let chosen = savegames(home).into_iter().find(|folder| folder.parent().map(file_name).as_deref() == account);
    chosen.or_else(|| savegame_folder(home))
}

fn played_at(path: &Path) -> Option<crate::PlayedAt> {
    let mut file = std::fs::File::open(path).ok()?;
    let mut header = vec![0; 4];
    file.read_exact(&mut header).ok()?;
    let end = u32::from_le_bytes([header[0], header[1], header[2], header[3]]) as usize;
    header.resize(end.max(4), 0);
    file.read_exact(&mut header[4..]).ok()?;
    crate::parse::played_at(&header)
}

pub fn played_last(folder: &Path, most: usize) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path());
    let recordings = entries.filter(|path| path.extension().is_some_and(|extension| extension == "aoe2record"));
    let mut dated: Vec<_> = recordings.filter_map(|path| played_at(&path).map(|played| (played, path))).collect();
    dated.sort_by(|a, b| b.cmp(a));
    dated.into_iter().take(most).map(|(_, path)| path).collect()
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SaveIn {
    #[default]
    #[serde(alias = "Downloads")]
    Local,
    Custom(PathBuf),
}

impl SaveIn {
    pub fn folder(&self, savegame: Option<PathBuf>) -> Result<PathBuf, String> {
        match self {
            Self::Local => savegame.ok_or_else(|| String::from("savegame folder cannot be found")),
            Self::Custom(folder) => Ok(folder.clone()),
        }
    }
}
