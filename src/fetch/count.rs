use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "i64", into = "i64")]
pub struct Bounded<const LEAST: u32, const MOST: u32, const FIRST: u32>(u32);

pub type FetchCount = Bounded<1, 100, 50>;
pub type RequestDelay = Bounded<1, 5, 1>;

impl<const LEAST: u32, const MOST: u32, const FIRST: u32> Bounded<LEAST, MOST, FIRST> {
    pub const LEAST: u32 = LEAST;
    pub const MOST: u32 = MOST;

    pub fn new(number: i64) -> Self {
        Self(number.clamp(i64::from(LEAST), i64::from(MOST)) as u32)
    }

    pub fn get(self) -> u32 {
        self.0
    }

    pub fn raise(self) -> Self {
        Self::new(i64::from(self.0) + 1)
    }

    pub fn lower(self) -> Self {
        Self::new(i64::from(self.0) - 1)
    }
}

impl<const LEAST: u32, const MOST: u32, const FIRST: u32> Default for Bounded<LEAST, MOST, FIRST> {
    fn default() -> Self {
        Self(FIRST)
    }
}

impl<const LEAST: u32, const MOST: u32, const FIRST: u32> From<i64> for Bounded<LEAST, MOST, FIRST> {
    fn from(number: i64) -> Self {
        Self::new(number)
    }
}

impl<const LEAST: u32, const MOST: u32, const FIRST: u32> From<Bounded<LEAST, MOST, FIRST>> for i64 {
    fn from(bounded: Bounded<LEAST, MOST, FIRST>) -> Self {
        i64::from(bounded.0)
    }
}
