use crate::ParseError;

const TEXT_MARK: [u8; 2] = [0x60, 0x0A];

pub struct Reader<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    pub fn position(&self) -> usize {
        self.position
    }

    pub fn at_end(&self) -> bool {
        self.position >= self.bytes.len()
    }

    pub fn take(&mut self, count: usize) -> Result<&'a [u8], ParseError> {
        let end = self.position.checked_add(count).filter(|end| *end <= self.bytes.len());
        let end = end.ok_or(ParseError::Truncated)?;
        let taken = &self.bytes[self.position..end];
        self.position = end;
        Ok(taken)
    }

    pub fn take_rest(&mut self) -> Result<&'a [u8], ParseError> {
        self.take(self.bytes.len() - self.position)
    }

    pub fn array<const N: usize>(&mut self) -> Result<[u8; N], ParseError> {
        let mut array = [0u8; N];
        array.copy_from_slice(self.take(N)?);
        Ok(array)
    }

    pub fn u16(&mut self) -> Result<u16, ParseError> {
        Ok(u16::from_le_bytes(self.array()?))
    }

    pub fn u32(&mut self) -> Result<u32, ParseError> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    pub fn text(&mut self) -> Result<String, ParseError> {
        if self.array::<2>()? != TEXT_MARK {
            return Err(ParseError::NotRecording);
        }
        let len = self.u16()? as usize;
        Ok(String::from_utf8_lossy(self.take(len)?).into_owned())
    }

    pub fn at_text(&self) -> bool {
        self.bytes[self.position..].starts_with(&TEXT_MARK)
    }

    pub fn pass_zeros(&mut self, run: usize) -> Result<(), ParseError> {
        let rest = &self.bytes[self.position..];
        let mut zeros = 0;
        let last = rest.iter().position(|byte| {
            zeros = if *byte == 0 { zeros + 1 } else { 0 };
            zeros == run
        });
        self.take(last.ok_or(ParseError::Truncated)? + 1).map(|_| ())
    }

    pub fn peek_u32(&self) -> Option<u32> {
        let mut ahead = Reader { bytes: self.bytes, position: self.position };
        ahead.u32().ok()
    }
}

fn four(block: &[u8], at: usize) -> [u8; 4] {
    let mut bytes = [0u8; 4];
    bytes.copy_from_slice(&block[at..at + 4]);
    bytes
}

pub fn word(block: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(four(block, at))
}

pub fn signed(block: &[u8], at: usize) -> i32 {
    i32::from_le_bytes(four(block, at))
}

pub fn float(block: &[u8], at: usize) -> f32 {
    f32::from_le_bytes(four(block, at))
}
