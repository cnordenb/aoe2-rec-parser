mod averages;
mod chat {
    pub mod events;
}
mod export;
mod fetch {
    pub mod count;
    pub mod fetching;
    pub mod http;
    pub mod results {
        pub mod match_pages;
        pub mod match_result;
        pub mod site_asker;
    }
    pub mod sources;
    pub mod steam;
    pub mod streak;
    pub mod zip;
}
mod format;
mod load;
pub mod gui {
    pub mod detail;
    pub mod filters {
        pub mod length_window;
    }
    pub mod dialogs {
        pub mod help;
        pub mod icons;
        pub mod open;
        pub mod options;
        pub mod profile;
        pub mod progress;
        pub mod report;
    }
    pub mod list;
    pub mod loader;
    pub mod menus {
        pub mod row_menu;
    }
    pub mod panel;
    pub mod reporting {
        pub mod chat_list;
    }
    pub mod starting {
        pub mod startup;
    }
    pub mod steam_ids;
    pub mod window;
}
mod names;
mod table {
    pub mod arrangement;
    pub mod browsing;
    pub mod clock;
    pub mod columns;
    pub mod global;
    pub mod length_filter;
    pub mod pictures;
}
mod report {
    pub mod chat_log;
    pub mod steps;
    pub mod text;
    pub mod violations;
    pub mod writing;
}
mod parse;
mod raw {
    pub mod kinds;
    pub mod listing;
}

use std::fmt;

pub use chat::events::{Event, Happening, Span};
pub use averages::{Averages, Chosen, averages, pickable};
pub use export::{players_csv, recordings_csv};
pub use fetch::count::{FetchCount, FetchDelay};
pub use fetch::fetching::{
    Arrived, Ask, Batch, Failure, FetchError, Loaded, Request, RetryAt, Streak, Tell, Told, fetch,
};
pub use fetch::results::match_pages::{Site, reveal};
pub use fetch::results::match_result::{Query, Verdict, load_decided};
pub use fetch::results::site_asker::{Asker, Asks, Wake};
pub use fetch::sources::FetchKind;
pub use fetch::http::{AutoRetry, Pacing, cancellable, getter, retrying, status_failure};
pub use fetch::steam::{SteamId, account_name, steam_id};
pub use fetch::streak::fetch_streak;
pub use format::{GameLength, PlayedAt, shown};
pub use load::{
    Collection, Held, LoadError, MAX_HELD, Mode, Progress, SaveIn, Stage, accounts, load, load_held, played_last,
    savegame_folder, savegame_of,
};
pub use names::Colour;
pub use table::arrangement::{Arrangement, Display};
pub use table::browsing::TickBy;
pub use table::clock::{DateForm, Hours, Time, Zone};
pub use table::columns::{Cell, Column};
pub use table::global::{Global, Labels};
pub use table::length_filter::LengthFilter;
pub use table::pictures::Icon;
pub use parse::parse;
pub use raw::listing::{RawExport, raw_text};
pub use report::chat_log::{ChatGroup, ChatLine, chat_log};
pub use report::steps::{Step, make_in_steps};
pub use report::violations::{NoViolations, Report, Violation, make_report};
pub use report::writing::{Packing, Written};

pub const TITLE: &str = "AoE2 Rec Parser";
pub const DONATE: &str = "https://ko-fi.com/hjoerleif";
pub const SUPPORT: Linked = Linked {
    before: "If you have any questions or feedback regarding AoE2 Rec Parser, you can reach out at ",
    link: "nordenbrink.fi/contact",
    url: "https://nordenbrink.fi/contact",
    after: ". You can also DM hjoerleif on Discord.",
};
pub const USAGE_RULES: Linked = Linked {
    before: "Age of Empires II © Microsoft Corporation. AoE2 Rec Parser was created under Microsoft's \"",
    link: "Game Content Usage Rules",
    url: "https://www.xbox.com/en-US/developers/rules",
    after: concat!(
        "\" using assets from Age of Empires II: Definitive Edition, and it is not endorsed by or affiliated with ",
        "Microsoft."
    ),
};
pub const SOURCE: Linked = Linked {
    before: "AoE2 Rec Parser is free and open source software: ",
    link: "https://github.com/cnordenb/aoe2-rec-parser",
    url: "https://github.com/cnordenb/aoe2-rec-parser",
    after: "",
};
pub const THANKS: [Linked; 2] = [
    Linked {
        before: "Special thanks to happyleavesaoc for ",
        link: "aoc-mgz",
        url: "https://github.com/happyleavesaoc/aoc-mgz",
        after: " and to Dennis Keil for the ",
    },
    Linked { before: "", link: "aoe2companion API", url: "https://github.com/denniske/aoe2companion-api", after: "." },
];
const CREATED: &str = "Created by Carl Nordenbrink, alias \"Hjörleif\".";

pub struct Linked {
    pub before: &'static str,
    pub link: &'static str,
    pub url: &'static str,
    pub after: &'static str,
}

impl Linked {
    pub fn text(&self) -> String {
        format!("{}{}{}", self.before, self.link, self.after)
    }
}

pub fn about() -> [String; 5] {
    [
        format!("{TITLE}, version {}", env!("CARGO_PKG_VERSION")),
        String::from(CREATED),
        USAGE_RULES.text(),
        SOURCE.text(),
        THANKS.iter().map(Linked::text).collect(),
    ]
}
const NO_TEAM: i8 = 1;
const SHORTEST_WITH_APM: u64 = 10_000;

#[derive(Clone, Debug, PartialEq)]
pub struct Recording {
    pub played_at: PlayedAt,
    pub build: Option<u32>,
    pub length: GameLength,
    pub settings: Settings,
    pub players: Vec<Player>,
    pub chat: Vec<ChatMessage>,
    pub events: Vec<Event>,
    pub recorded_winner: Vec<u8>,
    pub dropped: Option<bool>,
    pub match_id: Option<u64>,
    pub awaited: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub map: Option<&'static str>,
    pub game_type: Option<&'static str>,
    pub ranked: bool,
    pub victory: Option<&'static str>,
    pub starting_age: Option<&'static str>,
    pub starting_resources: Option<&'static str>,
    pub population: u32,
    pub speed: f32,
    pub map_size: Option<&'static str>,
    pub reveal_map: Option<&'static str>,
    pub ai_difficulty: Option<&'static str>,
    pub lock_teams: bool,
    pub lock_speed: bool,
    pub treaty_minutes: u32,
    pub cheats: bool,
    pub full_tech_tree: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Won,
    Lost,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub number: u8,
    pub name: String,
    pub team: i8,
    pub colour: Option<Colour>,
    pub civilization: Option<&'static str>,
    pub rating: Option<i32>,
    pub profile_id: Option<u32>,
    pub ai: bool,
    pub commands: u32,
    pub outcome: Option<Outcome>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Audience {
    All,
    Team,
    Player(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatMessage {
    pub at: GameLength,
    pub sender: String,
    pub audience: Audience,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseError {
    NotRecording,
    UnsupportedVersion,
    Truncated,
    UnknownOperation { kind: u32, offset: usize },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NotRecording => write!(f, "the file is not a recording"),
            Self::UnsupportedVersion => write!(f, "the recording is from an unsupported version of the game"),
            Self::Truncated => write!(f, "the recording ends too early"),
            Self::UnknownOperation { kind, offset } => {
                write!(f, "unknown operation {kind} at byte {offset} of the recording's body")
            }
        }
    }
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(if *self == Self::Won { "Won" } else { "Lost" })
    }
}

impl fmt::Display for Audience {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::All => f.write_str("All"),
            Self::Team => f.write_str("Team"),
            Self::Player(name) => write!(f, "To {name}"),
        }
    }
}

impl fmt::Display for ChatMessage {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}] {} ({}): {}", self.at, self.sender, self.audience, self.text)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selected {
    pub name: Option<String>,
    pub profile_id: Option<u32>,
}

impl From<&Player> for Selected {
    fn from(player: &Player) -> Self {
        Self { name: Some(player.name.clone()), profile_id: player.profile_id.filter(|_| !player.ai) }
    }
}

impl Selected {
    pub fn is(&self, player: &Player) -> bool {
        let other = Self::from(player);
        if self.profile_id.is_some() { self.profile_id == other.profile_id } else { *self == other }
    }
}

pub fn player_card(player: Option<&Selected>, steam: &SteamId) -> Vec<(&'static str, String)> {
    let Some(player) = player else { return vec![("Player", String::from("No player selected"))] };
    let (name, profile) = (shown(player.name.as_ref()), shown(player.profile_id));
    vec![("Name", name), ("Profile ID", profile), ("Steam ID", steam.to_string())]
}

pub fn team_name(index: usize) -> String {
    format!("Team {}", index + 1)
}

impl Player {
    fn team_key(&self) -> i32 {
        if self.team <= NO_TEAM { 1000 + i32::from(self.number) } else { i32::from(self.team) }
    }
}

fn yes_no(value: bool) -> String {
    String::from(if value { "Yes" } else { "No" })
}

impl Settings {
    fn rows(&self) -> Vec<(&'static str, String)> {
        let treaty =
            if self.treaty_minutes == 0 { String::from("None") } else { format!("{} min", self.treaty_minutes) };
        vec![
            ("Victory condition", shown(self.victory)),
            ("Starting age", shown(self.starting_age)),
            ("Starting resources", shown(self.starting_resources)),
            ("Population limit", self.population.to_string()),
            ("Game speed", format!("{:.1}x", self.speed)),
            ("Map size", shown(self.map_size)),
            ("Reveal map", shown(self.reveal_map)),
            ("AI difficulty", shown(self.ai_difficulty)),
            ("Teams locked", yes_no(self.lock_teams)),
            ("Speed locked", yes_no(self.lock_speed)),
            ("Treaty length", treaty),
            ("Cheats", yes_no(self.cheats)),
            ("Full tech tree", yes_no(self.full_tech_tree)),
        ]
    }
}

impl Recording {
    pub fn teams(&self) -> Vec<Vec<&Player>> {
        let mut keys: Vec<i32> = self.players.iter().map(Player::team_key).collect();
        keys.sort_unstable();
        keys.dedup();
        keys.iter().map(|key| self.players.iter().filter(|p| p.team_key() == *key).collect()).collect()
    }

    pub fn team_format(&self) -> String {
        self.team_format_joined("v")
    }

    pub fn team_format_joined(&self, joint: &str) -> String {
        let sizes: Vec<usize> = self.teams().iter().map(Vec::len).collect();
        if !self.settings.lock_teams {
            String::from("Open diplomacy")
        } else if sizes.len() > 2 && sizes.iter().all(|size| *size == 1) {
            String::from("Free for all")
        } else {
            sizes.iter().map(usize::to_string).collect::<Vec<_>>().join(joint)
        }
    }

    pub fn match_rows(&self) -> Vec<(&'static str, String)> {
        let mut rows = vec![
            ("Date played", self.played_at.to_string()),
            ("Length", self.length.to_string()),
            ("Map", shown(self.settings.map)),
            ("Game type", shown(self.settings.game_type)),
            ("Team format", self.team_format()),
            ("Ranked", String::from(self.ranked_text())),
            ("Winner", shown(self.winner())),
        ];
        rows.extend(self.settings_shown());
        rows
    }

    fn winner(&self) -> Option<String> {
        let teams = self.teams();
        let won = |player: &&Player| self.recorded_winner.contains(&player.number);
        let index = teams.iter().position(|team| team.iter().any(won))?;
        Some(if let [only] = teams[index][..] { only.name.clone() } else { team_name(index) })
    }

    pub fn has_winner(&self) -> bool {
        !self.recorded_winner.is_empty()
    }

    pub fn awaits_winner(&self) -> bool {
        self.awaited && !self.has_winner()
    }

    pub fn ranked_text(&self) -> &'static str {
        if self.settings.ranked { "Ranked" } else { "Unranked" }
    }

    pub fn apm(&self, player: &Player) -> Option<f64> {
        let minutes = self.length.millis() as f64 * f64::from(self.settings.speed.recip()) / 60_000.0;
        let long_enough = self.length.millis() >= SHORTEST_WITH_APM && minutes.is_finite();
        long_enough.then(|| f64::from(player.commands) / minutes)
    }

    pub fn settings_shown(&self) -> Vec<(&'static str, String)> {
        if self.settings.ranked { Vec::new() } else { self.settings.rows() }
    }
}
