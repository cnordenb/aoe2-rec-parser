use super::header::Save;
use super::reader::Reader;
use crate::ParseError;

const AI_END: usize = 4096;
const OLD_STRATEGIC_NUMBERS: usize = 59;

fn strings(reader: &mut Reader) -> Result<(), ParseError> {
    loop {
        if (1..255).contains(&reader.u32()?) {
            return Ok(());
        }
        reader.text()?;
    }
}

fn ai_files(reader: &mut Reader) -> Result<(), ParseError> {
    let files = u64::from(reader.u32()?) | (u64::from(reader.u32()?) << 32);
    for _ in 0..files {
        reader.take(4)?;
        reader.text()?;
        reader.take(4)?;
    }
    Ok(())
}

fn tables(reader: &mut Reader, save: Save) -> Result<(), ParseError> {
    reader.take(7 + save.adds(13, 13, 5))?;
    strings(reader)?;
    reader.take(8)?;
    (0..20).try_for_each(|_| strings(reader))?;
    let counted = reader.u32()? as usize;
    let strategic_numbers = if save.since(25, 22) { counted } else { OLD_STRATEGIC_NUMBERS };
    reader.take(strategic_numbers.saturating_mul(4))?;
    ai_files(reader)
}

fn lobby(reader: &mut Reader, save: Save) -> Result<(), ParseError> {
    reader.take(16 + save.adds(25, 2, 8))?;
    reader.text()?;
    reader.take(save.adds(25, 22, 8))?;
    reader.text()?;
    reader.take(19 + save.adds(13, 13, 5) + save.adds(13, 17, 9) + save.adds(20, 6, 1) + save.adds(20, 16, 8))?;
    reader.take(save.adds(25, 6, 21) + save.adds(25, 22, 4) + save.adds(26, 16, 8))?;
    reader.take(save.adds(37, 0, 3) + save.adds(50, 1, 8))?;
    ending(reader, save)
}

fn ending(reader: &mut Reader, save: Save) -> Result<(), ParseError> {
    reader.text()?;
    reader.take(5 + save.adds(13, 13, 1))?;
    if !save.since(13, 17) {
        reader.text()?;
    }
    reader.take(if save.since(13, 17) { 2 } else { 8 } + save.adds(37, 0, 8)).map(|_| ())
}

pub fn map_dimension(reader: &mut Reader, save: Save) -> Result<u32, ParseError> {
    tables(reader, save)?;
    lobby(reader, save)?;
    if reader.u32()? > 0 {
        reader.pass_zeros(AI_END)?;
    }
    reader.take(118)?;
    reader.u32()
}
