use crate::{Collection, Column, Held, Recording};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickBy {
    Only,
    Except,
    Also,
}

impl TickBy {
    pub fn held(shift: bool, ctrl: bool) -> Option<TickBy> {
        match (shift, ctrl) {
            (true, true) => Some(Self::Also),
            (true, false) => Some(Self::Only),
            (false, true) => Some(Self::Except),
            (false, false) => None,
        }
    }

    fn ticks(self, shown: bool, same: bool, ticked: bool) -> bool {
        match self {
            Self::Only => shown && same,
            Self::Except => shown && !same,
            Self::Also => ticked || (shown && same),
        }
    }
}

fn searched(recording: &Recording) -> String {
    let settings = &recording.settings;
    let mut values = vec![recording.team_format()];
    values.extend(recording.build.map(|build| build.to_string()));
    let of_players = recording.players.iter().flat_map(|player| [Some(player.name.as_str()), player.civilization]);
    let of_chat = recording.chat.iter().map(|message| Some(message.text.as_str()));
    let of_game = [settings.map, settings.game_type];
    values.extend(of_players.chain(of_chat).chain(of_game).flatten().map(String::from));
    values.join("\n").to_lowercase()
}

impl Collection {
    pub fn searching(&self) -> bool {
        !self.search.trim().is_empty()
    }

    pub fn shows(&self, held: &Held) -> bool {
        if !self.length.keeps(held.recording.length) {
            return false;
        }
        if !self.searching() {
            return true;
        }
        let values = searched(&held.recording);
        self.search.to_lowercase().split_whitespace().all(|word| values.contains(word))
    }

    pub fn shown(&self) -> Vec<usize> {
        let numbered = self.recordings.iter().enumerate();
        numbered.filter(|(_, held)| self.shows(held)).map(|(index, _)| index).collect()
    }

    pub fn unselect_hidden(&mut self) {
        let hidden = |index: &usize| self.recordings.get(*index).is_some_and(|held| !self.shows(held));
        if self.selected.as_ref().is_some_and(hidden) {
            self.selected = None;
        }
    }

    pub fn step(&mut self, down: bool) {
        let shown = self.shown();
        let at = self.selected.and_then(|selected| shown.iter().position(|index| *index == selected));
        let next = match (at, down) {
            (None, true) => shown.first(),
            (None, false) => shown.last(),
            (Some(at), true) => shown.get(at + 1),
            (Some(at), false) => shown.get(at.saturating_sub(1)),
        };
        self.selected = next.copied().or(self.selected);
    }

    pub fn tick_by(&mut self, column: Column, index: usize, how: TickBy) {
        let player = self.player.clone();
        let value = |held: &Held| column.value(&held.recording, player.as_ref());
        let Some(clicked) = self.recordings.get(index).map(value) else { return };
        let shown = self.shown();
        for (index, held) in self.recordings.iter_mut().enumerate() {
            held.ticked = how.ticks(shown.contains(&index), value(held) == clicked, held.ticked);
        }
    }
}
