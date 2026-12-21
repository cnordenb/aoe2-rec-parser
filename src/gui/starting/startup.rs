use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use crate::gui::dialogs::options::Options;
use crate::gui::loader::woken;
use crate::{Net, account_name, accounts, savegame_of};
use eframe::egui::{self, Context};

const QUESTION: &str = "Which account's savegame folder should be used?";

pub struct Startup {
    pending: bool,
    looked_up: bool,
    names: HashMap<String, String>,
    sender: Sender<(String, String)>,
    receiver: Receiver<(String, String)>,
}

impl Default for Startup {
    fn default() -> Self {
        let (sender, receiver) = channel();
        Self { pending: false, looked_up: false, names: HashMap::new(), sender, receiver }
    }
}

impl Startup {
    pub fn pending() -> Self {
        Self { pending: true, ..Self::default() }
    }

    fn look_up(&mut self, accounts: &[String], net: &Net, ctx: &Context) {
        for account in accounts.iter().filter(|_| !self.looked_up) {
            let (account, sender, ctx, net) = (account.clone(), self.sender.clone(), ctx.clone(), net.clone());
            thread::spawn(move || {
                let name = account_name(&account, &mut net.sending(woken(&ctx)));
                name.into_iter().for_each(|name| drop(sender.send((account.clone(), name))));
                ctx.request_repaint();
            });
        }
        self.looked_up = true;
        self.names.extend(self.receiver.try_iter());
    }

    fn question(&self, ctx: &Context, accounts: &[String]) -> Option<String> {
        let window = egui::Window::new("Account").resizable(false).collapsible(false);
        let shown = window.show(ctx, |ui| {
            ui.label(QUESTION);
            let clicked = |account: &&String| {
                let button = ui.button(self.names.get(*account).unwrap_or(account));
                button.on_hover_text("Use the savegame folder of this account.").clicked()
            };
            accounts.iter().filter(clicked).last().cloned()
        });
        shown.and_then(|shown| shown.inner.flatten())
    }
}

pub fn show(ctx: &Context, state: &mut Startup, home: &Path, options: &mut Options, net: &Net) -> Option<PathBuf> {
    if !state.pending {
        return None;
    }
    let accounts = accounts(home);
    if options.account.is_none() && accounts.len() > 1 {
        state.look_up(&accounts, net, ctx);
        options.account = Some(state.question(ctx, &accounts)?);
    }
    state.pending = false;
    savegame_of(home, options.account.as_deref()).filter(|_| options.startup)
}
