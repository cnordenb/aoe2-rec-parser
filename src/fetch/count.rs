use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "i64", into = "i64")]
pub struct FetchCount(u32);

impl FetchCount {
    pub const LEAST: u32 = 1;
    pub const MOST: u32 = 100;

    pub fn new(number: i64) -> Self {
        Self(number.clamp(i64::from(Self::LEAST), i64::from(Self::MOST)) as u32)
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

impl Default for FetchCount {
    fn default() -> Self {
        Self(50)
    }
}

impl From<i64> for FetchCount {
    fn from(number: i64) -> Self {
        Self::new(number)
    }
}

impl From<FetchCount> for i64 {
    fn from(count: FetchCount) -> Self {
        i64::from(count.0)
    }
}
