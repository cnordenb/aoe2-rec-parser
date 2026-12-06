use std::collections::BTreeMap;

use super::reader::{Reader, signed, word};
use crate::ParseError;

const MARKER_LEN: usize = 8;
const LEADERBOARDS: u32 = 2;

struct Backwards<'a> {
    bytes: &'a [u8],
    end: usize,
}

impl<'a> Backwards<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], ParseError> {
        let start = self.end.checked_sub(count).ok_or(ParseError::Truncated)?;
        let taken = &self.bytes[start..self.end];
        self.end = start;
        Ok(taken)
    }
}

pub fn ratings(postgame: Option<&[u8]>) -> Result<BTreeMap<u8, i32>, ParseError> {
    let Some(bytes) = postgame else { return Ok(BTreeMap::new()) };
    let mut blocks = Backwards { bytes, end: bytes.len() };
    let count = word(blocks.take(MARKER_LEN + 8)?, 0);
    let mut ratings = BTreeMap::new();
    for _ in 0..count {
        let head = blocks.take(8)?;
        let block = blocks.take(word(head, 0) as usize)?;
        if word(head, 4) == LEADERBOARDS {
            ratings = leaderboard(block)?;
        }
    }
    Ok(ratings)
}

fn leaderboard(block: &[u8]) -> Result<BTreeMap<u8, i32>, ParseError> {
    let mut reader = Reader::new(block);
    if reader.u32()? == 0 {
        return Ok(BTreeMap::new());
    }
    let entries = word(&reader.array::<10>()?, 6);
    let mut ratings = BTreeMap::new();
    for _ in 0..entries {
        let entry = reader.array::<12>()?;
        if let Ok(player) = u8::try_from(signed(&entry, 0) + 1) {
            ratings.insert(player, signed(&entry, 8));
        }
    }
    Ok(ratings)
}
