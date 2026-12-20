use std::fmt;
use std::path::PathBuf;

use super::chat_log::{chat_log, quoted};
use super::steps::failed;
use super::text::report_text;
use super::writing::{zip_count, zip_names};
use crate::{Held, Outcome, Player, Selected, SteamId, Streak};

const TEN_MINUTES: u64 = 600_000;
const LEAST_INCLUDED: usize = 5;
const FORBIDDEN: [char; 9] = ['<', '>', ':', '"', '/', '\u{5c}', '|', '?', '*'];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Violation {
    EloDeflation,
    DisconnectAbuse,
    ChatMessages,
    Custom,
}

impl Violation {
    pub const ALL: [Self; 4] = [Self::EloDeflation, Self::DisconnectAbuse, Self::ChatMessages, Self::Custom];

    const NAMES: [&str; 4] = ["Elo deflation", "Disconnect abuse", "Chat messages", "Custom"];

    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }

    pub fn tooltip(self) -> &'static str {
        match self {
            Self::EloDeflation => "Report the ranked matches shorter than 10 minutes that the reported player lost.",
            Self::DisconnectAbuse => {
                "Report every ranked match found with no recorded winner in which the reported player played."
            }
            Self::ChatMessages => "Report the ticked chat messages that the reported player sent.",
            Self::Custom => "Report the ticked matches in which the reported player played.",
        }
    }

    fn subject(self) -> &'static str {
        match self {
            Self::Custom => "",
            Self::ChatMessages => "Inappropriate chat messages",
            _ => self.name(),
        }
    }

    pub(super) fn least_included(self) -> usize {
        if matches!(self, Self::Custom | Self::ChatMessages) { 1 } else { LEAST_INCLUDED }
    }

    fn broken_by(self, player: &Player, held: &Held) -> bool {
        let recording = &held.recording;
        match self {
            Self::EloDeflation => {
                let short = recording.length.millis() < TEN_MINUTES;
                recording.settings.ranked && short && player.outcome == Some(Outcome::Lost)
            }
            Self::DisconnectAbuse => recording.settings.ranked && recording.dropped == Some(true),
            Self::ChatMessages => !quoted(held).is_empty(),
            Self::Custom => held.ticked,
        }
    }
}

#[derive(Debug)]
pub enum NoViolations {
    Matches,
    TickedMatches,
    TickedChat,
    Chat,
}

impl NoViolations {
    fn of(violation: Violation, held: &[Held], player: &Selected) -> Self {
        match violation {
            Violation::Custom => Self::TickedMatches,
            Violation::ChatMessages if chat_log(held, player).is_empty() => Self::Chat,
            Violation::ChatMessages => Self::TickedChat,
            _ => Self::Matches,
        }
    }
}

impl fmt::Display for NoViolations {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Matches => "no violating matches found",
            Self::TickedMatches => "no ticked matches with the selected player",
            Self::TickedChat => "no chat messages ticked",
            Self::Chat => "no chat messages available for selected player",
        })
    }
}

#[derive(Debug)]
pub struct Report {
    pub folder: String,
    pub subject: String,
    pub body: String,
    pub recordings: Vec<(String, PathBuf)>,
}

fn folder_name(name: Option<&str>, profile: u32) -> String {
    let named = name.map_or_else(|| profile.to_string(), |name| format!("{name} {profile}"));
    named.chars().map(|c| if FORBIDDEN.contains(&c) || c.is_control() { '_' } else { c }).collect()
}

fn violating(held: &Held, profile: u32, violation: Violation) -> bool {
    let recording = &held.recording;
    let player = recording.players.iter().find(|player| !player.ai && player.profile_id == Some(profile));
    player.is_some_and(|player| violation.broken_by(player, held))
}

fn within(held: &Held, streak: Option<&Streak>) -> bool {
    streak.is_none_or(|streak| (streak.from..=streak.to).contains(&held.recording.played_at))
}

pub(super) struct Chosen<'a> {
    profile: u32,
    streak: Option<&'a Streak>,
    included: Vec<&'a Held>,
}

pub(super) fn choose<'a>(
    held: &'a [Held],
    player: &Selected,
    violation: Violation,
    streak: Option<&'a Streak>,
) -> Result<Chosen<'a>, NoViolations> {
    let profile = player.profile_id.ok_or_else(|| NoViolations::of(violation, held, player))?;
    let streak = streak.filter(|_| violation == Violation::DisconnectAbuse);
    let kept = |held: &&Held| violating(held, profile, violation) && within(held, streak);
    let mut included: Vec<&Held> = held.iter().filter(kept).collect();
    if included.is_empty() {
        return Err(NoViolations::of(violation, held, player));
    }
    included.sort_by_key(|held| held.recording.played_at);
    Ok(Chosen { profile, streak, included })
}

impl Chosen<'_> {
    pub(super) fn folder(&self, player: &Selected) -> String {
        folder_name(player.name.as_deref(), self.profile)
    }

    pub(super) fn count(&self) -> usize {
        self.included.len()
    }

    pub(super) fn recordings(&self) -> Vec<(String, PathBuf)> {
        self.included.iter().map(|held| (held.file.clone(), held.path.clone())).collect()
    }

    pub(super) fn draft(&self, player: &Selected, steam: &SteamId, violation: Violation, zips: usize) -> Report {
        let zips = zip_names(zips);
        let body = report_text(violation, (player, self.profile, steam), self.streak, &self.included, &zips);
        let (folder, subject) = (self.folder(player), violation.subject().to_string());
        Report { folder, subject, body, recordings: self.recordings() }
    }
}

pub fn make_report(
    held: &[Held],
    player: &Selected,
    steam: &SteamId,
    violation: Violation,
    streak: Option<&Streak>,
) -> Result<Report, String> {
    let chosen = choose(held, player, violation, streak).map_err(|none| none.to_string())?;
    let zips = zip_count(&chosen.recordings()).map_err(failed)?;
    Ok(chosen.draft(player, steam, violation, zips))
}
