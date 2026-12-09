use std::io;
use std::path::Path;

use super::violations::{Report, Violation, choose};
use super::writing::{Written, write_zips};
use crate::{Held, Selected, SteamId, Streak};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Finding,
    Aggregating,
    Generating,
}

impl Step {
    pub const ALL: [Self; 3] = [Self::Finding, Self::Aggregating, Self::Generating];

    const NAMES: [&str; 3] = ["Finding violating matches", "Aggregating zip files of replays",
                                "Generating report draft"];

    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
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
    if chosen.count() < violation.least_included() {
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
