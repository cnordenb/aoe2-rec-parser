use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use crate::gui::loader::woken;
use crate::{Net, SteamId, steam_id};
use eframe::egui::Context;

pub struct SteamIds {
    known: HashMap<u32, SteamId>,
    sender: Sender<(u32, SteamId)>,
    receiver: Receiver<(u32, SteamId)>,
}

impl Default for SteamIds {
    fn default() -> Self {
        let (sender, receiver) = channel();
        Self { known: HashMap::new(), sender, receiver }
    }
}

fn look_up(profile: u32, sender: Sender<(u32, SteamId)>, ctx: Context, net: Net) {
    thread::spawn(move || {
        sender.send((profile, steam_id(profile, &mut net.sending(woken(&ctx))))).ok();
        ctx.request_repaint();
    });
}

impl SteamIds {
    pub fn of(&mut self, profile: Option<u32>, ctx: &Context, net: &Net) -> SteamId {
        while let Ok((profile, id)) = self.receiver.try_recv() {
            self.known.insert(profile, id);
        }
        let Some(profile) = profile else { return SteamId::Missing };
        let sender = &self.sender;
        *self.known.entry(profile).or_insert_with(|| {
            look_up(profile, sender.clone(), ctx.clone(), net.clone());
            SteamId::Looking
        })
    }
}
