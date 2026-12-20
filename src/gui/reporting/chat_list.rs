use std::collections::HashSet;
use std::path::PathBuf;

use crate::{ChatGroup, Held, Selected, chat_log};
use eframe::egui::{RichText, ScrollArea, Ui};

const HEIGHT: f32 = 220.0;
const NONE: &str = "The selected player sent no chat messages in the recordings held.";

#[derive(Default)]
pub struct Quoted(HashSet<(PathBuf, usize)>);

impl Quoted {
    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn applied(&self, mut held: Vec<Held>) -> Vec<Held> {
        for held in &mut held {
            let of_file = self.0.iter().filter(|(path, _)| *path == held.path);
            held.quoted = of_file.map(|(_, index)| *index).collect();
            held.quoted.sort_unstable();
        }
        held
    }

    fn toggle(&mut self, key: (PathBuf, usize)) {
        if !self.0.remove(&key) {
            self.0.insert(key);
        }
    }
}

fn group(ui: &mut Ui, group: &ChatGroup, quoted: &mut Quoted) {
    ui.strong(group.heading());
    for line in &group.lines {
        let text = line.message.to_string();
        if !line.own {
            ui.label(RichText::new(text).weak());
            continue;
        }
        let key = (group.held.path.clone(), line.index);
        let mut ticked = quoted.0.contains(&key);
        if ui.checkbox(&mut ticked, text).on_hover_text("Quote this chat message in the report.").changed() {
            quoted.toggle(key);
        }
    }
}

pub fn show(ui: &mut Ui, held: &[Held], player: &Selected, quoted: &mut Quoted) {
    let log = chat_log(held, player);
    if log.is_empty() {
        ui.label(NONE);
        return;
    }
    let list = ScrollArea::vertical().id_salt("chat messages").max_height(HEIGHT);
    list.show(ui, |ui| log.iter().for_each(|logged| group(ui, logged, quoted)));
}
