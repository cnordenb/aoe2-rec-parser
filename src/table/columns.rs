use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use crate::{Icon, Outcome, Player, Recording, Selected, shown};

const HEADINGS: [&str; 13] = [
    "Match ID",
    "Date played",
    "Game version",
    "Map",
    "Length",
    "Team format",
    "Game type",
    "Ranked",
    "Drop/Disconnect",
    "Has chats",
    "Outcome",
    "APM",
    "Civilisation",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub icon: Option<Icon>,
    pub text: String,
}

impl Cell {
    pub fn plain(text: String) -> Self {
        Self { icon: None, text }
    }

    fn marked(icon: Icon, text: &str) -> Self {
        Self { icon: Some(icon), text: String::from(text) }
    }

    fn pictured(name: Option<&'static str>, picture: fn(&str) -> Option<Icon>) -> Self {
        Self { icon: name.and_then(picture), text: shown(name) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Column {
    MatchId,
    DatePlayed,
    GameVersion,
    Map,
    Length,
    TeamFormat,
    GameType,
    Ranked,
    DropDisconnect,
    HasChats,
    Outcome,
    Apm,
    Civilisation,
}

fn played<'a>(recording: &'a Recording, player: Option<&Selected>) -> Option<&'a Player> {
    let selected = player?;
    recording.players.iter().find(|player| selected.is(player))
}

fn apm(recording: &Recording, player: Option<&Selected>) -> Option<f64> {
    recording.apm(played(recording, player)?)
}

fn outcome(recording: &Recording, player: Option<&Selected>) -> Cell {
    match played(recording, player).and_then(|player| player.outcome) {
        Some(Outcome::Won) => Cell::marked(Icon::WINNER, "Victory"),
        Some(Outcome::Lost) => Cell::marked(Icon::DEFEATED, "Defeat"),
        None => Cell::marked(Icon::NOT_AVAILABLE, "N/A"),
    }
}

fn has_chats(recording: &Recording) -> Cell {
    if recording.chat.is_empty() { Cell::marked(Icon::CHAT_OFF, "No") } else { Cell::marked(Icon::CHAT_ON, "Yes") }
}

fn dropped(recording: &Recording) -> Cell {
    match recording.dropped {
        Some(false) => Cell::marked(Icon::CONNECT_GOOD, "No"),
        Some(true) => Cell::marked(Icon::CONNECT_VERY_SLOW, "Yes"),
        None => Cell::marked(Icon::NOT_AVAILABLE, "N/A"),
    }
}

fn ranked(recording: &Recording) -> Cell {
    let icon = if recording.settings.ranked { Icon::GAME_RANKED } else { Icon::GAME_UNRANKED };
    Cell::marked(icon, recording.ranked_text())
}

fn civilization(recording: &Recording, player: Option<&Selected>) -> Cell {
    played(recording, player).map_or_else(|| Cell::plain(String::new()), Player::civilization_cell)
}

impl Player {
    pub fn civilization_cell(&self) -> Cell {
        Cell::pictured(self.civilization, Icon::of_civilization)
    }
}

fn rank(recording: &Recording, player: Option<&Selected>) -> u8 {
    match played(recording, player).and_then(|player| player.outcome) {
        Some(Outcome::Won) => 0,
        Some(Outcome::Lost) => 1,
        None => 2,
    }
}

fn apm_shown(recording: &Recording, player: Option<&Selected>) -> String {
    let shown_apm = |_| shown(apm(recording, player).map(|apm| format!("{apm:.0}")));
    played(recording, player).map_or_else(String::new, shown_apm)
}

impl Column {
    pub const ALL: [Column; 13] = [
        Self::MatchId,
        Self::DatePlayed,
        Self::GameVersion,
        Self::Map,
        Self::Length,
        Self::TeamFormat,
        Self::GameType,
        Self::Ranked,
        Self::DropDisconnect,
        Self::HasChats,
        Self::Outcome,
        Self::Apm,
        Self::Civilisation,
    ];

    pub fn heading(self) -> &'static str {
        HEADINGS[self as usize]
    }

    pub fn of_player(self) -> bool {
        matches!(self, Self::Outcome | Self::Apm | Self::Civilisation)
    }

    pub fn shown(player: bool, hidden: &[Column]) -> Vec<Column> {
        let kept = |column: &Column| (player || !column.of_player()) && !hidden.contains(column);
        Self::ALL.into_iter().filter(kept).collect()
    }

    fn of_recording(self, recording: &Recording) -> String {
        match self {
            Self::MatchId => shown(recording.match_id),
            Self::DatePlayed => recording.played_at.to_string(),
            Self::GameVersion => shown(recording.build),
            Self::Length => recording.length.to_string(),
            Self::TeamFormat => recording.team_format(),
            Self::GameType => shown(recording.settings.game_type),
            _ => String::new(),
        }
    }

    pub fn cell(self, recording: &Recording, player: Option<&Selected>) -> Cell {
        match self {
            Self::Map => Cell::pictured(recording.settings.map, Icon::of_map),
            Self::Ranked => ranked(recording),
            Self::DropDisconnect => dropped(recording),
            Self::HasChats => has_chats(recording),
            Self::Outcome => outcome(recording, player),
            Self::Apm => Cell::plain(apm_shown(recording, player)),
            Self::Civilisation => civilization(recording, player),
            _ => Cell::plain(self.of_recording(recording)),
        }
    }

    pub fn awaits(self, recording: &Recording) -> bool {
        match self {
            Self::DropDisconnect => recording.awaited,
            Self::Outcome => recording.awaits_winner(),
            _ => false,
        }
    }

    pub fn value(self, recording: &Recording, player: Option<&Selected>) -> String {
        self.cell(recording, player).text
    }

    pub(crate) fn order(self, a: &Recording, b: &Recording, player: Option<&Selected>) -> Ordering {
        match self {
            Self::MatchId => a.match_id.cmp(&b.match_id),
            Self::DatePlayed => a.played_at.cmp(&b.played_at),
            Self::Length => a.length.cmp(&b.length),
            Self::Outcome => rank(a, player).cmp(&rank(b, player)),
            Self::Apm => apm(a, player).partial_cmp(&apm(b, player)).unwrap_or(Ordering::Equal),
            _ => self.value(a, player).cmp(&self.value(b, player)),
        }
    }
}
