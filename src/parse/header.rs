use miniz_oxide::inflate::decompress_to_vec;

use super::players::{self, Slot};
use super::reader::{Reader, float, word};
use crate::format::PlayedAt;
use crate::{ParseError, Settings, names};

const GAME_VERSION: &[u8] = b"VER 9.4\0";
const NEW_SAVE_VERSION_MARK: u32 = 0xBF80_0000;
const SLOTS: usize = 8;

pub struct Header {
    pub played_at: PlayedAt,
    pub settings: Settings,
    pub slots: Vec<Slot>,
    pub end: usize,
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
    if reader.u32()? != NEW_SAVE_VERSION_MARK {
        return Err(ParseError::UnsupportedVersion);
    }
    reader.take(8)?;
    let played_at = PlayedAt::from_unix(reader.u32()?);
    let (settings, slots) = game(&mut reader)?;
    Ok(Header { played_at, settings, slots, end })
}

fn choices(reader: &mut Reader) -> Result<[u8; 48], ParseError> {
    reader.take(12)?;
    let dlcs = reader.u32()? as usize;
    reader.take(dlcs.saturating_mul(4))?;
    reader.array::<48>()
}

fn game(reader: &mut Reader) -> Result<(Settings, Vec<Slot>), ParseError> {
    let choices = choices(reader)?;
    let rules = reader.array::<58>()?;
    let slots = (0..SLOTS).map(|_| players::slot(reader)).collect::<Result<Vec<_>, _>>()?;
    let ranked = reader.array::<17>()?[16] == 1;
    let on = |at: usize| rules[at] == 1;
    let settings = Settings {
        map: names::map(word(&choices, 12)),
        game_type: names::game_type(word(&choices, 36)),
        ranked,
        victory: names::victory(word(&choices, 20)),
        starting_age: names::starting_age(word(&choices, 28)),
        starting_resources: names::starting_resources(word(&choices, 24)),
        population: word(&rules, 8),
        speed: float(&rules, 0),
        map_size: names::map_size(word(&choices, 4)),
        reveal_map: names::reveal_map(word(&choices, 16)),
        ai_difficulty: names::difficulty(u32::from(rules[30])),
        lock_teams: on(34),
        lock_speed: on(35),
        treaty_minutes: word(&rules, 4),
        cheats: on(37),
        full_tech_tree: on(32),
    };
    Ok((settings, slots))
}
