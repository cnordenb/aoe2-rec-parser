use miniz_oxide::inflate::decompress_to_vec;

use super::older;
use super::players::{self, Slot};
use super::reader::{Reader, float, word};
use crate::format::PlayedAt;
use crate::{ParseError, Settings, names};

const GAME_VERSION: &[u8] = b"VER 9.4\0";
const NEW_SAVE_VERSION_MARK: f32 = -1.0;
const SAVE_37: u32 = 37;
const SLOTS: usize = 8;

#[derive(Clone, Copy)]
pub struct Save(u32);

impl Save {
    fn read(reader: &mut Reader) -> Result<Self, ParseError> {
        let old = f32::from_le_bytes(reader.array()?);
        if old.to_bits() != NEW_SAVE_VERSION_MARK.to_bits() {
            return Ok(Self((f64::from(old) * 100.0).round() as u32));
        }
        let new = reader.u32()?;
        let version = if new == SAVE_37 { f64::from(new) } else { f64::from(new) / 65536.0 };
        Ok(Self((version * 100.0).round() as u32))
    }

    pub fn since(self, major: u32, minor: u32) -> bool {
        self.0 >= major * 100 + minor
    }

    pub fn adds(self, major: u32, minor: u32, bytes: usize) -> usize {
        if self.since(major, minor) { bytes } else { 0 }
    }

    pub fn names_map_size_first(self) -> bool {
        self.since(61, 50)
    }

    fn lists_used_slots_only(self) -> bool {
        self.since(37, 0) && !self.since(66, 30)
    }
}

pub struct Header {
    pub played_at: PlayedAt,
    pub build: Option<u32>,
    pub settings: Settings,
    pub slots: Vec<Slot>,
    pub end: usize,
}

struct Rules {
    numbers: [u8; 24],
    flags: [u8; 15],
}

fn unpacked(file: &[u8]) -> Result<(Vec<u8>, usize), ParseError> {
    let end = Reader::new(file).u32().map_err(|_| ParseError::NotRecording)? as usize;
    let compressed = file.get(8..end).ok_or(ParseError::NotRecording)?;
    Ok((decompress_to_vec(compressed).map_err(|_| ParseError::NotRecording)?, end))
}

pub fn read(file: &[u8]) -> Result<Header, ParseError> {
    let (header, end) = unpacked(file)?;
    let fields = header.strip_prefix(GAME_VERSION).ok_or(ParseError::NotRecording)?;
    let mut reader = Reader::new(fields);
    let save = Save::read(&mut reader)?;
    if !save.since(12, 97) {
        return Err(ParseError::UnsupportedVersion);
    }
    let (build, played_at) = origin(&mut reader, save)?;
    let (settings, slots) = game(&mut reader, save)?;
    Ok(Header { played_at, build, settings, slots, end })
}

fn origin(reader: &mut Reader, save: Save) -> Result<(Option<u32>, PlayedAt), ParseError> {
    let build = if save.since(25, 22) { Some(reader.u32()?) } else { None };
    let played_at = if save.since(26, 16) { PlayedAt::from_unix(reader.u32()?) } else { PlayedAt::unknown() };
    Ok((build, played_at))
}

fn choices(reader: &mut Reader) -> Result<[u8; 48], ParseError> {
    reader.take(12)?;
    let dlcs = reader.u32()? as usize;
    reader.take(dlcs.saturating_mul(4))?;
    reader.array::<48>()
}

fn rules(reader: &mut Reader, save: Save) -> Result<Rules, ParseError> {
    let numbers = reader.array::<24>()?;
    reader.take(4 + save.adds(61, 50, 1))?;
    let flags = reader.array::<15>()?;
    reader.take(4 + save.adds(13, 34, 8) + save.adds(25, 6, 1) + save.adds(50, 1, 1))?;
    Ok(Rules { numbers, flags })
}

fn slots(reader: &mut Reader, save: Save, players: u32) -> Result<Vec<Slot>, ParseError> {
    let used = if save.lists_used_slots_only() { players as usize } else { SLOTS };
    let unused = SLOTS.checked_sub(used).ok_or(ParseError::NotRecording)?;
    let slots = (0..used).map(|_| players::slot(reader, save)).collect::<Result<Vec<_>, _>>()?;
    reader.take(12)?;
    (0..unused).try_for_each(|_| players::unused(reader, save))?;
    Ok(slots)
}

fn sizes(reader: &mut Reader, save: Save, first: u32, flag: u8) -> Result<(u32, u32), ParseError> {
    if save.names_map_size_first() {
        return Ok((first, u32::from(flag)));
    }
    Ok((older::map_dimension(reader, save)?, first))
}

fn game(reader: &mut Reader, save: Save) -> Result<(Settings, Vec<Slot>), ParseError> {
    let choices = choices(reader)?;
    let Rules { numbers, flags } = rules(reader, save)?;
    let slots = slots(reader, save, word(&numbers, 12))?;
    let ranked = reader.array::<5>()?[4] == 1;
    let (dimension, difficulty) = sizes(reader, save, word(&choices, 4), flags[1])?;
    let on = |at: usize| flags[at] == 1;
    let settings = Settings {
        map: names::map(word(&choices, 12)),
        game_type: names::game_type(word(&choices, 36)),
        ranked,
        victory: names::victory(word(&choices, 20)),
        starting_age: names::starting_age(word(&choices, 28)),
        starting_resources: names::starting_resources(word(&choices, 24)),
        population: word(&numbers, 8),
        speed: float(&numbers, 0),
        map_size: names::map_size(dimension),
        reveal_map: names::reveal_map(word(&choices, 16)),
        ai_difficulty: names::difficulty(difficulty),
        lock_teams: on(5),
        lock_speed: on(6),
        treaty_minutes: word(&numbers, 4),
        cheats: on(8),
        full_tech_tree: on(3),
    };
    Ok((settings, slots))
}
