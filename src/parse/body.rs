use std::collections::BTreeMap;

use super::reader::{Reader, word};
use crate::ParseError;
use crate::format::GameLength;

const META_LEN: usize = 32;
const CHECKSUM_LEN: usize = 360;
const VIEW_LOCK_LEN: usize = 12;
const ACTION_TRAILER_LEN: usize = 4;
const CHAT: u32 = 4;
const POSTGAME: u32 = 6;
const RESIGN: u8 = 11;
const GAME: u8 = 103;
const CHEAT: u8 = 6;
const WINNING_CHEAT_CODES: [(u8, &str); 2] = [(105, "black death"), (114, "i r winner")];

pub enum Operation<'a> {
    Action(&'a [u8]),
    Sync(u32),
    ViewLock,
    Chat(&'a [u8]),
    Postgame(&'a [u8]),
}

#[derive(Default)]
pub struct Body<'a> {
    pub millis: u64,
    pub commands: BTreeMap<u8, u32>,
    pub resigned: Vec<(GameLength, u8)>,
    pub victor: Option<u8>,
    pub chat: Vec<(GameLength, &'a [u8])>,
    pub postgame: Option<&'a [u8]>,
}

pub fn read(bytes: &[u8]) -> Result<Body<'_>, ParseError> {
    let mut reader = Reader::new(bytes);
    reader.take(META_LEN)?;
    let mut body = Body::default();
    while !reader.at_end() {
        body.take(operation(&mut reader)?);
    }
    Ok(body)
}

pub fn operations(bytes: &[u8]) -> Result<(&[u8], Vec<Operation<'_>>), ParseError> {
    let mut reader = Reader::new(bytes);
    let start = reader.take(META_LEN)?;
    let mut found = Vec::new();
    while !reader.at_end() {
        found.push(operation(&mut reader)?);
    }
    Ok((start, found))
}

fn operation<'a>(reader: &mut Reader<'a>) -> Result<Operation<'a>, ParseError> {
    let offset = reader.position();
    match reader.u32()? {
        1 => action(reader),
        2 => sync(reader),
        3 => reader.take(VIEW_LOCK_LEN).map(|_| Operation::ViewLock),
        CHAT => chat(reader),
        POSTGAME => reader.take_rest().map(Operation::Postgame),
        kind => Err(ParseError::UnknownOperation { kind, offset }),
    }
}

fn action<'a>(reader: &mut Reader<'a>) -> Result<Operation<'a>, ParseError> {
    let len = reader.u32()? as usize;
    let payload = reader.take(len)?;
    reader.take(ACTION_TRAILER_LEN)?;
    Ok(Operation::Action(payload))
}

fn sync<'a>(reader: &mut Reader<'a>) -> Result<Operation<'a>, ParseError> {
    let millis = reader.u32()?;
    let checksum = if reader.peek_u32() == Some(0) { CHECKSUM_LEN } else { 0 };
    reader.take(checksum)?;
    Ok(Operation::Sync(millis))
}

fn chat<'a>(reader: &mut Reader<'a>) -> Result<Operation<'a>, ParseError> {
    let len = word(&reader.array::<8>()?, 4) as usize;
    reader.take(len).map(Operation::Chat)
}

pub fn cheat_code(payload: &[u8]) -> Option<&'static str> {
    match payload {
        [GAME, _, _, _, CHEAT, 0, 0, 0, _, _, number, ..] => {
            WINNING_CHEAT_CODES.iter().find(|(known, _)| known == number).map(|(_, text)| *text)
        }
        _ => None,
    }
}

impl<'a> Body<'a> {
    fn take(&mut self, operation: Operation<'a>) {
        match operation {
            Operation::Action(payload) => self.act(payload),
            Operation::Sync(millis) => self.millis += u64::from(millis),
            Operation::Chat(text) => self.chat.push((GameLength::from_millis(self.millis), text)),
            Operation::Postgame(block) => self.postgame = Some(block),
            Operation::ViewLock => {}
        }
    }

    fn act(&mut self, payload: &[u8]) {
        let [kind, player, ..] = payload else { return };
        *self.commands.entry(*player).or_default() += 1;
        if *kind == RESIGN {
            self.resigned.push((GameLength::from_millis(self.millis), *player));
        }
        self.victor = self.victor.or_else(|| cheat_code(payload).map(|_| *player));
    }
}
