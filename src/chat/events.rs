use std::fmt;

use crate::format::GameLength;
use crate::{Audience, ChatMessage, Recording};

pub const AGES: [&str; 4] = ["Dark", "Feudal", "Castle", "Imperial"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Happening {
    Advanced(&'static str),
    Resigned,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub at: GameLength,
    pub player: String,
    pub happening: Happening,
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.happening {
            Happening::Advanced(age) => write!(f, "{} advanced to the {age} Age.", self.player),
            Happening::Resigned => write!(f, "{} resigned.", self.player),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub colour: Option<[u8; 3]>,
}

fn plain(text: String) -> Span {
    Span { text, colour: None }
}

impl Recording {
    fn name_span(&self, name: &str) -> Span {
        let player = self.players.iter().find(|player| player.name == name);
        Span { text: name.to_owned(), colour: player.and_then(|player| player.colour).map(|colour| colour.rgb) }
    }

    fn message_line(&self, message: &ChatMessage) -> Vec<Span> {
        let (time, sender) = (plain(format!("[{}] ", message.at)), self.name_span(&message.sender));
        match &message.audience {
            Audience::Player(name) => {
                let said = plain(format!("): {}", message.text));
                vec![time, sender, plain(String::from(" (To ")), self.name_span(name), said]
            }
            audience => vec![time, sender, plain(format!(" ({audience}): {}", message.text))],
        }
    }

    fn event_line(&self, event: &Event) -> Vec<Span> {
        let text = Span { text: event.to_string(), ..self.name_span(&event.player) };
        vec![plain(format!("[{}] ", event.at)), text]
    }

    pub fn chat_lines(&self) -> Vec<Vec<Span>> {
        let messages = self.chat.iter().map(|message| (message.at, self.message_line(message)));
        let events = self.events.iter().map(|event| (event.at, self.event_line(event)));
        let mut lines: Vec<(GameLength, Vec<Span>)> = messages.chain(events).collect();
        lines.sort_by_key(|(at, _)| *at);
        lines.into_iter().map(|(_, line)| line).collect()
    }
}
