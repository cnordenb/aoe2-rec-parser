use std::fmt;

const SECONDS_PER_DAY: u32 = 86_400;
pub(crate) const NOT_AVAILABLE: &str = "N/A";

pub fn shown<T: fmt::Display>(value: Option<T>) -> String {
    value.map_or_else(|| String::from(NOT_AVAILABLE), |known| known.to_string())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PlayedAt(Option<u32>);

impl PlayedAt {
    pub fn from_unix(seconds: u32) -> Self {
        Self(Some(seconds))
    }

    pub fn unknown() -> Self {
        Self(None)
    }

    pub fn unix(&self) -> Option<u32> {
        self.0
    }
}

pub(crate) fn civil_date(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

pub(crate) fn unix_seconds(year: i64, month: i64, day: i64, clock: [i64; 3]) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    days * i64::from(SECONDS_PER_DAY) + clock[0] * 3600 + clock[1] * 60 + clock[2]
}

impl fmt::Display for PlayedAt {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let Some(seconds) = self.0 else { return f.write_str(NOT_AVAILABLE) };
        let (year, month, day) = civil_date(i64::from(seconds / SECONDS_PER_DAY));
        write!(f, "{year:04}-{month:02}-{day:02} {} UTC", Clock(u64::from(seconds % SECONDS_PER_DAY)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GameLength(u64);

impl GameLength {
    pub fn from_millis(millis: u64) -> Self {
        Self(millis)
    }

    pub fn millis(&self) -> u64 {
        self.0
    }
}

impl fmt::Display for GameLength {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        Clock(self.0 / 1000).fmt(f)
    }
}

struct Clock(u64);

impl fmt::Display for Clock {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:02}:{:02}:{:02}", self.0 / 3600, self.0 / 60 % 60, self.0 % 60)
    }
}
