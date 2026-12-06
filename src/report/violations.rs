use std::fmt;
use std::path::PathBuf;

use crate::{Held, Outcome, Player, Recording, Selected, SteamId, shown};

const TEN_MINUTES: u64 = 600_000;
const FORBIDDEN: [char; 9] = ['<', '>', ':', '"', '/', '\u{5c}', '|', '?', '*'];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Violation {
    EloDeflation,
    DisconnectAbuse,
}

impl Violation {
    pub const ALL: [Self; 2] = [Self::EloDeflation, Self::DisconnectAbuse];

    pub fn name(self) -> &'static str {
        match self {
            Self::EloDeflation => "Elo deflation",
            Self::DisconnectAbuse => "Disconnect abuse",
        }
    }

    fn broken_by(self, player: &Player, recording: &Recording) -> bool {
        match self {
            Self::EloDeflation => {
                let short = recording.length.millis() < TEN_MINUTES;
                recording.settings.ranked && short && player.outcome == Some(Outcome::Lost)
            }
            Self::DisconnectAbuse => !recording.has_winner(),
        }
    }
}

#[derive(Debug)]
pub struct NoViolations;

impl fmt::Display for NoViolations {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "no violating matches found")
    }
}

#[derive(Debug)]
pub struct Report {
    pub folder: String,
    pub text: String,
    pub recordings: Vec<(String, PathBuf)>,
}

fn folder_name(name: Option<&str>, profile: u32) -> String {
    let named = name.map_or_else(|| profile.to_string(), |name| format!("{name} {profile}"));
    named.chars().map(|c| if FORBIDDEN.contains(&c) || c.is_control() { '_' } else { c }).collect()
}

fn violating(held: &Held, profile: u32, violation: Violation) -> bool {
    let recording = &held.recording;
    let player = recording.players.iter().find(|player| !player.ai && player.profile_id == Some(profile));
    player.is_some_and(|player| violation.broken_by(player, recording))
}

pub fn make_report(
    held: &[Held],
    player: &Selected,
    steam: &SteamId,
    violation: Violation,
) -> Result<Report, NoViolations> {
    let profile = player.profile_id.ok_or(NoViolations)?;
    let mut included: Vec<&Held> = held.iter().filter(|held| violating(held, profile, violation)).collect();
    if included.is_empty() {
        return Err(NoViolations);
    }
    included.sort_by_key(|held| held.recording.played_at);
    let (name, steam) = (player.name.as_deref(), shown(if let SteamId::Found(id) = steam { Some(id) } else { None }));
    let mut text = format!("Subject: {}\n\n", violation.name());
    text += &format!("Reporting player {} (profile ID {profile}, Steam ID {steam}).\n", shown(name));
    included.iter().for_each(|held| text += &format!("{}\n", held.recording.played_at));
    let recordings = included.iter().map(|held| (held.file.clone(), held.path.clone())).collect();
    Ok(Report { folder: folder_name(name, profile), text, recordings })
}
