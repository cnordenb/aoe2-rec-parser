use super::chat_log::{quoted, quotes};
use super::violations::Violation;
use crate::fetch::results::match_result::match_id;
use crate::{Held, Selected, SteamId, Streak};

const STATS: &str = "https://www.ageofempires.com/stats/?profileId=";
const CONDUCT: &str = concat!(
    " This blatant disconnect abuse constitutes engaging in behaviour to purposefully undermine matches and goes ",
    "against the spirit of the game. This is counter to World's Edge's code of conduct."
);

fn reporting(player: &Selected, profile: u32, steam: &SteamId) -> String {
    let name = player.name.as_deref().map_or_else(String::new, |name| format!(" {name}"));
    let steam = if let SteamId::Found(id) = steam { format!(", Steam ID {id}") } else { String::new() };
    format!("Reporting player{name} (profile ID {profile}{steam}).")
}

fn claims(streak: &Streak, profile: u32, count: usize) -> String {
    let wins = streak.wins;
    let source = format!("{STATS}{profile}&game=age2&matchType=3");
    let claimed = format!(" They currently have a \"win streak\" of {wins} according to {source}.");
    format!(
        "{claimed} This \"win streak\" spans at least {count} ranked games with a \"win rate\" of 100%: {wins}/{count}."
    )
}

fn listed(names: &[String]) -> String {
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => names.concat(),
    }
}

fn found(zips: &[String]) -> String {
    if zips.is_empty() {
        String::from("You can find their replay files as attachments.")
    } else {
        format!("You can find their replay files in {}.", listed(zips))
    }
}

fn following(count: usize, within: bool, zips: &[String]) -> String {
    let span = if within { " within the span of the \"win streak\"" } else { "" };
    format!("The following {count} matches are disconnects{span}. {}", found(zips))
}

fn match_line(held: &Held) -> String {
    let played = held.recording.played_at.to_string();
    let (date, time) = played.split_once(' ').unwrap_or((&played, ""));
    let id = match_id(&held.file).map_or_else(String::new, |id| format!("Match: {id}, "));
    format!("{id}Date: {date}, Time: {time}, Replay: {}", held.file)
}

fn disconnect_abuse(streak: Option<&Streak>, profile: u32, count: usize, zips: &[String]) -> String {
    let claimed = streak.map_or_else(String::new, |streak| claims(streak, profile, count));
    format!("{claimed}{CONDUCT}\n\n{}\n\n", following(count, streak.is_some(), zips))
}

fn chat_messages(included: &[&Held], zips: &[String]) -> String {
    let count: usize = included.iter().map(|held| quoted(held).len()).sum();
    let sent = format!("\n\nThe following {count} chat messages were sent by the reported player.");
    let lines = included.iter().map(|held| format!("{}\n{}", match_line(held), quotes(held)));
    format!("{sent} {}\n\n{}", found(zips), lines.collect::<String>())
}

fn attached(zips: &[String]) -> String {
    let named = || format!("The following concerned matches are attached in {}.", listed(zips));
    format!("\n\n{}\n\n", if zips.is_empty() { found(zips) } else { named() })
}

pub(super) fn report_text(
    violation: Violation,
    (player, profile, steam): (&Selected, u32, &SteamId),
    streak: Option<&Streak>,
    included: &[&Held],
    zips: &[String],
) -> String {
    let mut text = reporting(player, profile, steam);
    match violation {
        Violation::EloDeflation => {
            included.iter().for_each(|held| text += &format!("\n{}", held.recording.played_at));
            return text + "\n";
        }
        Violation::DisconnectAbuse => text += &disconnect_abuse(streak, profile, included.len(), zips),
        Violation::ChatMessages => return text + &chat_messages(included, zips),
        Violation::Custom => text += &attached(zips),
    }
    included.iter().for_each(|held| text += &format!("{}\n", match_line(held)));
    text
}
