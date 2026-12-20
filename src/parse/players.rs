use std::collections::BTreeMap;

use super::header::Save;
use super::reader::{Reader, signed, word};
use crate::{Outcome, ParseError, Player, names};

const HUMAN: u32 = 2;
const NO_PROFILE: u32 = u32::MAX;

pub struct Slot {
    number: i32,
    colour: i32,
    team: i8,
    civilization: u32,
    name: String,
    kind: u32,
    profile: u32,
}

fn names(reader: &mut Reader, save: Save) -> Result<String, ParseError> {
    reader.text()?;
    reader.take(1)?;
    let ai_name = reader.text()?;
    if save.since(66, 30) {
        reader.text()?;
    }
    let name = reader.text()?;
    Ok(if name.is_empty() { ai_name } else { name })
}

fn custom_civilizations(reader: &mut Reader, save: Save) -> Result<(), ParseError> {
    if !save.names_map_size_first() {
        return Ok(());
    }
    let count = reader.u32()? as usize;
    reader.take(save.adds(63, 0, count.saturating_mul(4))).map(|_| ())
}

pub fn unused(reader: &mut Reader, save: Save) -> Result<(), ParseError> {
    reader.take(12 + save.adds(61, 50, 4))?;
    reader.text()?;
    reader.take(1)?;
    reader.text()?;
    reader.text()?;
    reader.take(38 + save.adds(64, 30, 4)).map(|_| ())
}

pub fn slot(reader: &mut Reader, save: Save) -> Result<Slot, ParseError> {
    let choice = reader.array::<24>()?;
    custom_civilizations(reader, save)?;
    let name = names(reader, save)?;
    let identity = reader.array::<16>()?;
    reader.take(10 - save.adds(25, 22, 8) + save.adds(25, 6, 8) + save.adds(64, 30, 4))?;
    if reader.at_text() {
        reader.text()?;
    }
    Ok(Slot {
        number: signed(&identity, 12),
        colour: signed(&choice, 4),
        team: choice[10] as i8,
        civilization: word(&choice, 20),
        name,
        kind: word(&identity, 0),
        profile: word(&identity, 4),
    })
}

pub fn present(slots: Vec<Slot>) -> Vec<Player> {
    slots.into_iter().filter_map(|slot| Some((u8::try_from(slot.number).ok()?, slot))).map(player).collect()
}

fn player((number, slot): (u8, Slot)) -> Player {
    Player {
        number,
        name: slot.name,
        team: slot.team,
        colour: names::colour(slot.colour),
        civilization: names::civilization(slot.civilization),
        rating: None,
        profile_id: (slot.profile != NO_PROFILE).then_some(slot.profile),
        ai: slot.kind != HUMAN,
        commands: 0,
        outcome: None,
    }
}

pub fn count(players: &mut [Player], commands: &BTreeMap<u8, u32>, ratings: &BTreeMap<u8, i32>) {
    for player in players {
        player.commands = commands.get(&player.number).copied().unwrap_or(0);
        player.rating = ratings.get(&player.number).copied();
    }
}

fn winners<'a>(resigned: &[u8], victor: Option<u8>, teams: &'a [Vec<u8>]) -> Option<&'a Vec<u8>> {
    if let Some(victor) = victor {
        return teams.iter().find(|team| team.contains(&victor));
    }
    let gone = |number: &u8| resigned.contains(number);
    let untouched = only(teams.iter().filter(|team| !team.iter().any(gone)));
    let standing = || only(teams.iter().filter(|team| !team.iter().all(gone)));
    untouched.or_else(standing).filter(|_| !resigned.is_empty())
}

fn only<'a>(mut teams: impl Iterator<Item = &'a Vec<u8>>) -> Option<&'a Vec<u8>> {
    teams.next().filter(|_| teams.next().is_none())
}

pub fn decide(players: &mut [Player], resigned: &[u8], victor: Option<u8>, teams: &[Vec<u8>]) {
    let Some(winners) = winners(resigned, victor, teams) else { return };
    for player in players {
        let won = winners.contains(&player.number);
        player.outcome = Some(if won { Outcome::Won } else { Outcome::Lost });
    }
}

pub fn winners_of(players: &[Player]) -> Vec<u8> {
    players.iter().filter(|player| player.outcome == Some(Outcome::Won)).map(|player| player.number).collect()
}
