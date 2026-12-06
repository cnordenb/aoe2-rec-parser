#![allow(dead_code)]

use miniz_oxide::deflate::compress_to_vec;

const SAVE_VERSION: u32 = 0x0044_E666;
const BUILD: u32 = 185_872;
const META: [u32; 8] = [5, 500, 1, 1, 1, 0, 0, 0];
const SEPARATOR: [u8; 4] = [0xA3, 0x5F, 0x02, 0x00];
pub const HUMAN: u32 = 2;
pub const COMPUTER: u32 = 4;

#[derive(Clone)]
pub struct Slot {
    pub number: i32,
    pub colour: i32,
    pub team: i8,
    pub civilization: u32,
    pub name: &'static str,
    pub kind: u32,
    pub profile: u32,
}

impl Slot {
    pub fn human(number: i32, team: i8, name: &'static str) -> Self {
        let profile = 1000 + number as u32;
        Self { number, colour: number - 1, team, civilization: 1, name, kind: HUMAN, profile }
    }

    pub fn computer(number: i32, team: i8) -> Self {
        Self { kind: COMPUTER, profile: u32::MAX, ..Self::human(number, team, "AI") }
    }

    fn empty() -> Self {
        Self { number: -1, colour: -1, team: 0, civilization: 1, name: "", kind: 1, profile: u32::MAX }
    }
}

#[derive(Clone)]
pub struct Game {
    pub timestamp: u32,
    pub map_dimension: u32,
    pub map: u32,
    pub reveal_map: u32,
    pub victory: u32,
    pub resources: u32,
    pub starting_age: u32,
    pub game_type: u32,
    pub speed: f32,
    pub treaty: u32,
    pub population: u32,
    pub difficulty: u8,
    pub full_tech_tree: u8,
    pub lock_teams: u8,
    pub lock_speed: u8,
    pub cheats: u8,
    pub ranked: u8,
    pub slots: Vec<Slot>,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            timestamp: 0,
            map_dimension: 120,
            map: 9,
            reveal_map: 0,
            victory: 1,
            resources: 0,
            starting_age: 2,
            game_type: 0,
            speed: 1.7,
            treaty: 0,
            population: 200,
            difficulty: 0,
            full_tech_tree: 0,
            lock_teams: 1,
            lock_speed: 1,
            cheats: 0,
            ranked: 0,
            slots: vec![Slot::human(1, 2, "Alice"), Slot::human(2, 3, "Bob")],
        }
    }
}

fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn text(value: &str) -> Vec<u8> {
    let mut bytes = vec![0x60, 0x0A];
    bytes.extend((value.len() as u16).to_le_bytes());
    bytes.extend(value.as_bytes());
    bytes
}

fn slot(slot: &Slot) -> Vec<u8> {
    let mut bytes = words(&[0]);
    bytes.extend(slot.colour.to_le_bytes());
    bytes.extend([0xFF, 0x02, slot.team as u8]);
    bytes.extend([0u8; 9]);
    bytes.extend(words(&[slot.civilization, 0]));
    bytes.extend(text(""));
    bytes.push(0);
    bytes.extend(text(""));
    bytes.extend(text(slot.name));
    bytes.extend(text(slot.name));
    bytes.extend(words(&[slot.kind, slot.profile, 0]));
    bytes.extend(slot.number.to_le_bytes());
    bytes.extend([0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 100, 0, 0, 0, 0, 0, 0, 0]);
    bytes.extend(text(""));
    bytes
}

fn settings(game: &Game) -> Vec<u8> {
    let mut bytes = words(&[0, 1000, 1, 1, 2, 3, game.map_dimension, game.map, game.map, game.reveal_map]);
    bytes.extend(words(&[game.victory, game.resources, game.starting_age, 5, game.game_type]));
    bytes.extend(SEPARATOR.repeat(2));
    bytes.extend(game.speed.to_le_bytes());
    bytes.extend(words(&[game.treaty, game.population, game.slots.len() as u32, 8, 0]));
    bytes.extend(SEPARATOR);
    bytes.extend([0, 1, game.difficulty, 0, game.full_tech_tree, 0, game.lock_teams, game.lock_speed, 1]);
    bytes.extend([game.cheats, 1, 1, 1, 0, 1, 1]);
    bytes.extend([0u8; 14]);
    let mut slots = game.slots.clone();
    slots.resize(8, Slot::empty());
    slots.iter().for_each(|s| bytes.extend(slot(s)));
    bytes.extend([0u8; 12]);
    bytes.extend(SEPARATOR);
    bytes.extend([game.ranked, 1]);
    bytes
}

pub fn recording(game: &Game, operations: &[Vec<u8>]) -> Vec<u8> {
    let mut header = b"VER 9.4\0".to_vec();
    header.extend((-1.0f32).to_le_bytes());
    header.extend(words(&[SAVE_VERSION, BUILD, game.timestamp]));
    header.extend(settings(game));
    header.extend([0u8; 64]);
    let compressed = compress_to_vec(&header, 6);
    let mut file = words(&[compressed.len() as u32 + 8, 0]);
    file.extend(compressed);
    file.extend(words(&META));
    operations.iter().for_each(|op| file.extend(op));
    file
}

pub fn sync(millis: u32) -> Vec<u8> {
    words(&[2, millis])
}

pub fn checksum_sync(millis: u32) -> Vec<u8> {
    let mut op = words(&[2, millis, 0]);
    op.extend([7u8; 356]);
    op
}

pub fn view_lock() -> Vec<u8> {
    let mut op = words(&[3]);
    op.extend([1u8; 12]);
    op
}

fn action_of(payload: &[u8]) -> Vec<u8> {
    let mut op = words(&[1, payload.len() as u32]);
    op.extend(payload);
    op.extend(words(&[0]));
    op
}

pub fn action(payload_len: u32) -> Vec<u8> {
    action_of(&vec![9u8; payload_len as usize])
}

pub fn command(player: u8) -> Vec<u8> {
    action_of(&[0, player, 4, 0, 0, 0, 0])
}

pub fn resign(player: u8) -> Vec<u8> {
    action_of(&[11, player, 1, 0, 0])
}

pub fn chat(text: &str) -> Vec<u8> {
    let mut op = words(&[4, u32::MAX, text.len() as u32]);
    op.extend(text.as_bytes());
    op
}

fn line(player: u8, channel: u8, message: &str, taunt: i32, extra: &str) -> Vec<u8> {
    let head = format!(r#"{{"player":{player},"channel":{channel},"message":"{message}","tauntNumber":{taunt}"#);
    chat(&format!(r#"{head},"messageAGP":"@#{player}{message}"{extra}}}"#))
}

pub fn said(player: u8, channel: u8, message: &str) -> Vec<u8> {
    line(player, channel, message, -1, "")
}

pub fn taunt(player: u8, number: u8) -> Vec<u8> {
    line(player, 0, &number.to_string(), i32::from(number), "")
}

pub fn postgame() -> Vec<u8> {
    let mut op = words(&[6, 3_899_890, 4, 1, 1, 1]);
    op.extend([0xCE, 0xA4, 0x59, 0xB1, 0x05, 0xDB, 0x7B, 0x43]);
    op
}

pub fn ratings(by_number: &[(i32, i32)]) -> Vec<u8> {
    let mut board = words(&[1, 3]);
    board.extend([1, 1]);
    board.extend(words(&[by_number.len() as u32]));
    by_number.iter().for_each(|(number, rating)| board.extend(words(&[(*number - 1) as u32, 7, *rating as u32])));
    let mut op = words(&[6, 1000, 4, 1]);
    op.extend(&board);
    op.extend(words(&[board.len() as u32, 2, 2, 1]));
    op.extend([0xCE, 0xA4, 0x59, 0xB1, 0x05, 0xDB, 0x7B, 0x43]);
    op
}

pub fn said_to(player: u8, destination: u32, message: &str) -> Vec<u8> {
    line(player, 0, message, -1, &format!(r#","destinationMap":{destination}"#))
}
