use std::path::Path;
use std::process::Command;

use super::match_result::{asker, match_id};
use crate::Held;

const ITEMS: [&str; 3] =
    ["View match in ageofempires.com", "View match in aoe2insights.com", "View match in aoe2companion.com"];
const DETAILS: &str = "https://www.ageofempires.com/stats/match-details/?matchId=";
const INSIGHTS: &str = "https://www.aoe2insights.com/match/";
const COMPANION: &str = "https://www.aoe2companion.com/matches/";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    AgeOfEmpires,
    Insights,
    Companion,
}

impl Site {
    pub const ALL: [Self; 3] = [Self::AgeOfEmpires, Self::Insights, Self::Companion];

    pub fn item(self) -> &'static str {
        ITEMS[self as usize]
    }

    pub fn page(self, held: &Held) -> Option<String> {
        let id = match_id(&held.file)?;
        let profile = asker(&held.recording).map_or_else(String::new, |profile| format!("&profileId={profile}"));
        Some(match self {
            Self::AgeOfEmpires => format!("{DETAILS}{id}&game=age2{profile}"),
            Self::Insights => format!("{INSIGHTS}{id}/"),
            Self::Companion => format!("{COMPANION}{id}"),
        })
    }
}

pub fn reveal(file: &Path) -> Command {
    let mut command = Command::new("explorer");
    command.arg("/select,").arg(file);
    command
}
