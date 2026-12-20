use crate::{ChatMessage, Held, Selected};

pub struct ChatLine<'a> {
    pub index: usize,
    pub own: bool,
    pub message: &'a ChatMessage,
}

pub struct ChatGroup<'a> {
    pub held: &'a Held,
    pub lines: Vec<ChatLine<'a>>,
}

impl ChatGroup<'_> {
    pub fn heading(&self) -> String {
        self.held.recording.played_at.to_string()
    }
}

fn group<'a>(held: &'a Held, player: &Selected) -> Option<ChatGroup<'a>> {
    let name = &held.recording.players.iter().find(|played| player.is(played))?.name;
    let line = |(index, message): (usize, &'a ChatMessage)| ChatLine { index, own: message.sender == *name, message };
    let lines: Vec<ChatLine> = held.recording.chat.iter().enumerate().map(line).collect();
    lines.iter().any(|line| line.own).then_some(ChatGroup { held, lines })
}

pub fn chat_log<'a>(held: &'a [Held], player: &Selected) -> Vec<ChatGroup<'a>> {
    let mut groups: Vec<ChatGroup> = held.iter().filter_map(|held| group(held, player)).collect();
    groups.sort_by_key(|group| group.held.recording.played_at);
    groups
}

pub(super) fn quoted(held: &Held) -> Vec<&ChatMessage> {
    held.quoted.iter().filter_map(|index| held.recording.chat.get(*index)).collect()
}

fn quote(message: &ChatMessage) -> String {
    format!("{} [{}] \"{}\"\n", message.at, message.audience, message.text)
}

pub(super) fn quotes(held: &Held) -> String {
    quoted(held).into_iter().map(quote).collect()
}
