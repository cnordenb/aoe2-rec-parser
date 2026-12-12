use chrono::{Local, Offset, TimeZone};
use serde::{Deserialize, Serialize};

use crate::PlayedAt;
use crate::format::{NOT_AVAILABLE, civil_date, unix_seconds};

const HOUR: i64 = 3600;
const DAY: i64 = 86_400;
const LAST: i64 = 0;
const DATE_FORMS: [&str; 4] = ["YYYY-MM-DD", "DD/MM/YYYY", "MM/DD/YYYY", "DD.MM.YYYY"];
const NAMES: [(i8, &str, &str); 18] = [
    (-10, "HST", ""),
    (-9, "AKST", "AKDT"),
    (-8, "PST", "PDT"),
    (-7, "MST", "MDT"),
    (-6, "CST", "CDT"),
    (-5, "EST", "EDT"),
    (-4, "AST", "ADT"),
    (-3, "BRT", ""),
    (1, "CET", "CEST"),
    (2, "EET", "EEST"),
    (3, "MSK", ""),
    (4, "GST", ""),
    (5, "PKT", ""),
    (7, "ICT", ""),
    (8, "CST", ""),
    (9, "JST", ""),
    (10, "AEST", "AEDT"),
    (12, "NZST", "NZDT"),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hours {
    #[default]
    TwentyFour,
    Twelve,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Zone {
    #[default]
    Utc,
    Local,
    Offset(i8),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DateForm {
    #[default]
    YearFirst,
    DayFirst,
    MonthFirst,
    DayFirstDotted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Time {
    pub hours: Hours,
    pub zone: Zone,
    pub date: DateForm,
    pub daylight: bool,
    pub seconds: bool,
}

impl Default for Time {
    fn default() -> Self {
        let (hours, zone, date) = (Hours::default(), Zone::default(), DateForm::default());
        Self { hours, zone, date, daylight: true, seconds: true }
    }
}

struct Turn {
    month: i64,
    sunday: i64,
    hour: i64,
}

impl Turn {
    fn at(&self, year: i64) -> i64 {
        let day = if self.sunday == LAST {
            let end = unix_seconds(year, self.month + 1, 1, [0; 3]) / DAY - 1;
            end - (end + 4).rem_euclid(7)
        } else {
            let first = unix_seconds(year, self.month, 1, [0; 3]) / DAY;
            first + (10 - first).rem_euclid(7) + 7 * (self.sunday - 1)
        };
        day * DAY + self.hour * HOUR
    }
}

fn turns(offset: i8) -> Option<(Turn, Turn)> {
    let hour = 1 + i64::from(offset);
    match offset {
        1 | 2 => Some((Turn { month: 3, sunday: LAST, hour }, Turn { month: 10, sunday: LAST, hour })),
        -9..=-4 => Some((Turn { month: 3, sunday: 2, hour: 2 }, Turn { month: 11, sunday: 1, hour: 1 })),
        10 => Some((Turn { month: 10, sunday: 1, hour: 2 }, Turn { month: 4, sunday: 1, hour: 2 })),
        12 => Some((Turn { month: 9, sunday: LAST, hour: 2 }, Turn { month: 4, sunday: 1, hour: 2 })),
        _ => None,
    }
}

fn summer(standard: i64, offset: i8) -> bool {
    let Some((from, to)) = turns(offset) else { return false };
    let year = civil_date(standard.div_euclid(DAY)).0;
    let (from, to) = (from.at(year), to.at(year));
    if from < to { from <= standard && standard < to } else { standard >= from || standard < to }
}

fn offset_text(seconds: i64) -> String {
    let sign = if seconds < 0 { '-' } else { '+' };
    let minutes = seconds.abs() / 60 % 60;
    let part = if minutes == 0 { String::new() } else { format!(":{minutes:02}") };
    format!("UTC {sign}{}{part}", seconds.abs() / HOUR)
}

fn name(standard: i64, summer: bool) -> String {
    let known = NAMES.iter().find(|(offset, _, _)| i64::from(*offset) * HOUR == standard);
    let named = known.map(|(_, standard, summer_name)| if summer { *summer_name } else { *standard });
    let shifted = standard + if summer { HOUR } else { 0 };
    named.filter(|name| !name.is_empty()).map_or_else(|| offset_text(shifted), String::from)
}

fn local_offset(at: i64) -> i64 {
    let found = Local.timestamp_opt(at, 0).single();
    found.map_or(0, |time| i64::from(time.offset().fix().local_minus_utc()))
}

fn local(at: i64) -> (i64, bool) {
    let year = civil_date(at.div_euclid(DAY)).0;
    let winter = local_offset(unix_seconds(year, 1, 1, [12, 0, 0]));
    let standard = winter.min(local_offset(unix_seconds(year, 7, 1, [12, 0, 0])));
    (standard, local_offset(at) > standard)
}

impl Zone {
    pub fn choices() -> Vec<Zone> {
        let hours = (-12..=12).filter(|hour| *hour != 0).map(Zone::Offset);
        [Zone::Utc, Zone::Local].into_iter().chain(hours).collect()
    }

    pub fn label(self) -> String {
        match self {
            Self::Utc => String::from("UTC"),
            Self::Local => String::from("Local"),
            Self::Offset(hours) => {
                let offset = offset_text(i64::from(hours) * HOUR);
                let known = NAMES.iter().find(|(named, _, _)| *named == hours);
                known.map_or(offset.clone(), |(_, name, _)| format!("{offset} ({name})"))
            }
        }
    }

    pub fn has_summer(self) -> bool {
        match self {
            Self::Utc => false,
            Self::Local => true,
            Self::Offset(hours) => turns(hours).is_some(),
        }
    }

    fn placed(self, at: i64) -> (i64, bool) {
        match self {
            Self::Utc => (0, false),
            Self::Local => local(at),
            Self::Offset(hours) => {
                let standard = i64::from(hours) * HOUR;
                (standard, summer(at + standard, hours))
            }
        }
    }
}

impl DateForm {
    pub const ALL: [DateForm; 4] = [Self::YearFirst, Self::DayFirst, Self::MonthFirst, Self::DayFirstDotted];

    pub fn label(self) -> &'static str {
        DATE_FORMS[self as usize]
    }

    fn written(self, (year, month, day): (i64, i64, i64)) -> String {
        match self {
            Self::YearFirst => format!("{year:04}-{month:02}-{day:02}"),
            Self::DayFirst => format!("{day:02}/{month:02}/{year:04}"),
            Self::MonthFirst => format!("{month:02}/{day:02}/{year:04}"),
            Self::DayFirstDotted => format!("{day:02}.{month:02}.{year:04}"),
        }
    }
}

impl Time {
    fn clock(&self, second_of_day: i64) -> String {
        let (hour, minute, second) = (second_of_day / HOUR, second_of_day / 60 % 60, second_of_day % 60);
        let seconds = if self.seconds { format!(":{second:02}") } else { String::new() };
        match self.hours {
            Hours::TwentyFour => format!("{hour:02}:{minute:02}{seconds}"),
            Hours::Twelve => {
                let half = if hour < 12 { "AM" } else { "PM" };
                format!("{:02}:{minute:02}{seconds} {half}", (hour + 11) % 12 + 1)
            }
        }
    }

    pub fn shown(&self, played: PlayedAt) -> String {
        let Some(at) = played.unix().map(i64::from) else { return String::from(NOT_AVAILABLE) };
        let (standard, in_summer) = self.zone.placed(at);
        let summer = in_summer && self.daylight;
        let shown = at + standard + if summer { HOUR } else { 0 };
        let zone = if self.zone == Zone::Utc { String::from("UTC") } else { name(standard, summer) };
        let date = self.date.written(civil_date(shown.div_euclid(DAY)));
        format!("{date} {} {zone}", self.clock(shown.rem_euclid(DAY)))
    }
}
