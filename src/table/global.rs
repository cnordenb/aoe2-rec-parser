use serde::{Deserialize, Serialize};

use crate::format::NOT_AVAILABLE;
use crate::table::clock::Time;
use crate::{Cell, Column, Recording, Selected};

const WRITTEN_OUT: [(&str, &str); 3] = [("RM", "Random Map"), ("DM", "Death Match"), ("EW", "Empire Wars")];
const IN_DETAIL: [Column; 4] = [Column::DatePlayed, Column::Map, Column::GameType, Column::TeamFormat];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Labels {
    #[default]
    Brief,
    Verbose,
}

impl Labels {
    pub fn text(self, text: &str) -> String {
        match (self, text) {
            (Self::Brief, _) => text.to_owned(),
            (Self::Verbose, NOT_AVAILABLE) => String::from("Not available"),
            (Self::Verbose, "APM") => String::from("Actions per minute"),
            (Self::Verbose, _) => text.replace(" APM", " actions per minute"),
        }
    }

    fn game_type(self, short: String) -> String {
        let long = WRITTEN_OUT.iter().find(|(brief, _)| self == Self::Verbose && *brief == short);
        long.map_or(short, |(_, long)| String::from(*long))
    }

    fn joint(self) -> &'static str {
        if self == Self::Verbose { " vs " } else { "v" }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Global {
    pub time: Time,
    pub labels: Labels,
}

impl Global {
    pub fn cell(&self, column: Column, recording: &Recording, player: Option<&Selected>) -> Cell {
        let cell = column.cell(recording, player);
        let text = match column {
            Column::DatePlayed => self.time.shown(recording.played_at),
            Column::GameType => self.labels.game_type(cell.text),
            Column::TeamFormat => recording.team_format_joined(self.labels.joint()),
            _ => cell.text,
        };
        Cell { icon: cell.icon, text: self.labels.text(&text) }
    }

    pub fn match_cells(&self, recording: &Recording) -> Vec<(&'static str, Cell)> {
        let column = |label| IN_DETAIL.into_iter().find(|column| column.heading() == label);
        let plain = |text: String| Cell::plain(self.labels.text(&text));
        let cell = |label, text| column(label).map_or_else(|| plain(text), |column| self.cell(column, recording, None));
        recording.match_rows().into_iter().map(|(label, text)| (label, cell(label, text))).collect()
    }
}
