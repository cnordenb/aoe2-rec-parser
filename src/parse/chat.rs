use serde::Deserialize;

use crate::format::GameLength;
use crate::{Audience, ChatMessage, Player, names};

const GAME_NOTICE: &str = "<player_id,";
const TO_ALL: i32 = 1;

#[derive(Deserialize)]
struct Line {
    player: u8,
    channel: i32,
    message: String,
    #[serde(rename = "tauntNumber", default)]
    taunt: i32,
    #[serde(rename = "messageAGP", default)]
    shown_in_game: String,
    #[serde(rename = "destinationMap")]
    destination: Option<u32>,
}

pub fn messages(chat: &[(GameLength, &[u8])], players: &[Player]) -> Vec<ChatMessage> {
    chat.iter().filter_map(|(at, text)| message(*at, text, players)).collect()
}

fn message(at: GameLength, text: &[u8], players: &[Player]) -> Option<ChatMessage> {
    let line: Line = serde_json::from_slice(text).ok()?;
    let sent = at.millis() > 0 && !line.shown_in_game.is_empty() && !line.message.contains(GAME_NOTICE);
    let sender = players.iter().find(|player| player.number == line.player).filter(|_| sent)?;
    let number = u32::try_from(line.taunt).ok();
    let taunt = number.and_then(|number| Some(format!("{number} ({})", names::taunt(number)?)));
    let text = taunt.unwrap_or_else(|| line.message.trim().to_owned());
    let audience = audience(&line, sender, players);
    Some(ChatMessage { at, sender: sender.name.clone(), audience, text })
}

fn audience(line: &Line, sender: &Player, players: &[Player]) -> Audience {
    let others: Vec<&Player> = players.iter().filter(|player| player.number != sender.number).collect();
    let Some(map) = line.destination else {
        let all = line.channel == TO_ALL || others.len() == 1;
        return if all { Audience::All } else { Audience::Team };
    };
    let reached: Vec<&&Player> = others.iter().filter(|player| map & (1 << (player.number + 1)) != 0).collect();
    match reached.as_slice() {
        _ if reached.len() == others.len() => Audience::All,
        [one] => Audience::Player(one.name.clone()),
        _ => Audience::Team,
    }
}
