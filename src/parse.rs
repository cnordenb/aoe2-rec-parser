mod body;
mod chat;
mod header;
mod older;
mod players;
mod postgame;
mod reader;

pub use body::{Operation, cheat_code};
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
        events: Vec::new(),
        recorded_winner: Vec::new(),
        dropped: None,
        match_id: None,
        awaited: false,
    };
    players::count(&mut recording.players, &body.commands, &ratings);
    let teams: Vec<Vec<u8>> = recording.teams().iter().map(|team| team.iter().map(|p| p.number).collect()).collect();
    let victor = body.victor.filter(|_| recording.settings.cheats);
    let resigned: Vec<u8> = body.resigned.iter().map(|(_, player)| *player).collect();
    players::decide(&mut recording.players, &resigned, victor, &teams);
    recording.recorded_winner = players::winners_of(&recording.players);
    recording.chat = chat::messages(&body.chat, &recording.players);
    recording.events = chat::events(&body, &recording.players, recording.settings.starting_age);
    Ok(recording)
}

pub fn played_at(header: &[u8]) -> Option<crate::PlayedAt> {
    header::read(header).ok().map(|header| header.played_at)
}

pub struct Raw<'a> {
    pub recording: Recording,
    pub start: &'a [u8],
    pub operations: Vec<Operation<'a>>,
}

pub fn raw(file: &[u8]) -> Result<Raw<'_>, ParseError> {
    let end = header::read(file)?.end;
    let (start, operations) = body::operations(&file[end..])?;
    Ok(Raw { recording: parse(file)?, start, operations })
}
