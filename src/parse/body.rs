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

#[derive(Default)]
pub struct Body<'a> {
    pub millis: u64,
    pub commands: BTreeMap<u8, u32>,
    pub resigned: Vec<u8>,
    pub chat: Vec<(GameLength, &'a [u8])>,
    pub postgame: Option<&'a [u8]>,
}

pub fn read(bytes: &[u8]) -> Result<Body<'_>, ParseError> {
    let mut reader = Reader::new(bytes);
    reader.take(META_LEN)?;
    let mut body = Body::default();
    while !reader.at_end() {
        operation(&mut reader, &mut body)?;
    }
    Ok(body)
}

fn operation<'a>(reader: &mut Reader<'a>, body: &mut Body<'a>) -> Result<(), ParseError> {
    let offset = reader.position();
    match reader.u32()? {
        1 => action(reader, body),
        2 => sync(reader, body),
        3 => reader.take(VIEW_LOCK_LEN).map(|_| ()),
        CHAT => chat(reader, body),
        POSTGAME => {
            body.postgame = Some(reader.take_rest()?);
            Ok(())
        }
        kind => Err(ParseError::UnknownOperation { kind, offset }),
    }
}

fn action(reader: &mut Reader, body: &mut Body) -> Result<(), ParseError> {
    let len = reader.u32()? as usize;
    let payload = reader.take(len)?;
    reader.take(ACTION_TRAILER_LEN)?;
    if let [kind, player, ..] = payload {
        *body.commands.entry(*player).or_default() += 1;
        if *kind == RESIGN {
            body.resigned.push(*player);
        }
    }
    Ok(())
}

fn sync(reader: &mut Reader, body: &mut Body) -> Result<(), ParseError> {
    body.millis += u64::from(reader.u32()?);
    if reader.peek_u32() == Some(0) {
        reader.take(CHECKSUM_LEN)?;
    }
    Ok(())
}

fn chat<'a>(reader: &mut Reader<'a>, body: &mut Body<'a>) -> Result<(), ParseError> {
    let len = word(&reader.array::<8>()?, 4) as usize;
    let text = reader.take(len)?;
    body.chat.push((GameLength::from_millis(body.millis), text));
    Ok(())
}
