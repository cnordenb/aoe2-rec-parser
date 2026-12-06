mod maps;
mod tables;
mod taunts;

use tables::{
    CIVILIZATIONS, COLOURS, DIFFICULTIES, GAME_TYPES, MAP_SIZES, REVEAL_MAP, STARTING_AGES, STARTING_RESOURCES,
    VICTORY_CONDITIONS,
};

fn listed(table: &[(u32, &'static str)], id: u32) -> Option<&'static str> {
    table.iter().find(|(key, _)| *key == id).map(|(_, name)| *name)
}

fn counted(table: &[&'static str], number: u32) -> Option<&'static str> {
    let index = usize::try_from(number).ok()?.checked_sub(1)?;
    table.get(index).copied()
}

pub fn civilization(id: u32) -> Option<&'static str> {
    counted(&CIVILIZATIONS, id)
}

pub fn taunt(number: u32) -> Option<&'static str> {
    counted(&taunts::TAUNTS, number)
}

pub fn map(id: u32) -> Option<&'static str> {
    listed(&maps::MAPS, id)
}

pub fn game_type(id: u32) -> Option<&'static str> {
    listed(&GAME_TYPES, id)
}

pub fn victory(id: u32) -> Option<&'static str> {
    listed(&VICTORY_CONDITIONS, id)
}

pub fn starting_resources(id: u32) -> Option<&'static str> {
    listed(&STARTING_RESOURCES, id)
}

pub fn starting_age(id: u32) -> Option<&'static str> {
    listed(&STARTING_AGES, id.saturating_sub(2))
}

pub fn reveal_map(id: u32) -> Option<&'static str> {
    listed(&REVEAL_MAP, id)
}

pub fn difficulty(id: u32) -> Option<&'static str> {
    listed(&DIFFICULTIES, id)
}

pub fn map_size(dimension: u32) -> Option<&'static str> {
    listed(&MAP_SIZES, dimension)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colour {
    pub name: &'static str,
    pub rgb: [u8; 3],
}

pub fn colour(id: i32) -> Option<Colour> {
    let (name, rgb) = usize::try_from(id).ok().and_then(|index| COLOURS.get(index)).copied()?;
    Some(Colour { name, rgb })
}
