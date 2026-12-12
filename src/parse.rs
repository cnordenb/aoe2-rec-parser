mod body;
mod chat;
mod header;
mod older;
mod players;
mod postgame;
mod reader;

use crate::format::GameLength;
use crate::{ParseError, Recording};

pub fn parse(file: &[u8]) -> Result<Recording, ParseError> {
    let header = header::read(file)?;
    let body = body::read(&file[header.end..])?;
    let ratings = postgame::ratings(body.postgame)?;
    let mut recording = Recording {
        played_at: header.played_at,
        build: header.build,
        length: GameLength::from_millis(body.millis),
        settings: header.settings,
        players: players::present(header.slots),
        chat: Vec::new(),
    };
    players::count(&mut recording.players, &body.commands, &ratings);
    let teams: Vec<Vec<u8>> = recording.teams().iter().map(|team| team.iter().map(|p| p.number).collect()).collect();
    players::decide(&mut recording.players, &body.resigned, &teams);
    recording.chat = chat::messages(&body.chat, &recording.players);
    Ok(recording)
}
