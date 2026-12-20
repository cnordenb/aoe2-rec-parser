use std::io;
use std::path::Path;

use super::violations::{Report, Violation, choose};
use super::writing::{Packed, Packing, Written, pack};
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
        self.name_for(Packing::Zipped)
    }

    pub fn name_for(self, packing: Packing) -> &'static str {
        match (self, packing) {
            (Self::Aggregating, Packing::Loose) => "Aggregating files of replays",
            _ => Self::NAMES[self as usize],
        }
    }

    pub fn working(self) -> String {
        self.working_for(Packing::Zipped)
    }

    pub fn working_for(self, packing: Packing) -> String {
        format!("{}...", self.name_for(packing))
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
    skip: bool,
    done: &mut dyn FnMut(Step, Packing),
) -> Result<(Report, Written), String> {
    let chosen = choose(held, player, violation, streak).map_err(|none| none.to_string())?;
    if chosen.count() < violation.least_included() {
        return Err(String::from("not enough data"));
    }
    let packing = Packing::of(skip, chosen.count());
    done(Step::Finding, packing);
    let folder = reports.join(chosen.folder(player));
    let Packed { zips, oversized } = pack(&folder, &chosen.recordings(), packing).map_err(failed)?;
    done(Step::Aggregating, packing);
    let report = chosen.draft(player, steam, violation, zips);
    report.write_text(&folder).map_err(failed)?;
    done(Step::Generating, packing);
    Ok((report, Written { folder, zips, oversized }))
}
