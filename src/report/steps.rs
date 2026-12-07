use std::io;
use std::path::Path;

use super::violations::{Report, Violation, choose};
use super::writing::{Written, write_zips};
use crate::{Held, Selected, SteamId, Streak};

const LEAST_INCLUDED: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Finding,
    Aggregating,
    Generating,
}

impl Step {
    pub const ALL: [Self; 3] = [Self::Finding, Self::Aggregating, Self::Generating];

    pub fn name(self) -> &'static str {
        match self {
            Self::Finding => "Finding violating matches",
            Self::Aggregating => "Aggregating zip files of replays",
            Self::Generating => "Generating report draft",
        }
    }

    pub fn working(self) -> String {
        format!("{}...", self.name())
    }
}

pub(super) fn failed(error: io::Error) -> String {
    format!("Could not make the report: {error}")
}

pub fn make_in_steps(
    held: &[Held],
    (player, steam): (&Selected, &SteamId),
    violation: Violation,
    streak: Option<&Streak>,
    reports: &Path,
    done: &mut dyn FnMut(Step),
) -> Result<(Report, Written), String> {
    let chosen = choose(held, player, violation, streak).map_err(|none| none.to_string())?;
    if chosen.count() < LEAST_INCLUDED {
        return Err(String::from("not enough data"));
    }
    done(Step::Finding);
    let folder = reports.join(chosen.folder(player));
    let zips = write_zips(&folder, &chosen.recordings()).map_err(failed)?;
    done(Step::Aggregating);
    let report = chosen.draft(player, steam, violation, zips);
    report.write_text(&folder).map_err(failed)?;
    done(Step::Generating);
    Ok((report, Written { folder, zips }))
}
