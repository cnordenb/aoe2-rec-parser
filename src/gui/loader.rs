use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::thread;

use aoe2_rec_parser::{Held, LoadError, Mode, Progress, load_held};
use eframe::egui::Context;

type Loaded = Vec<Result<Held, LoadError>>;

enum Message {
    Progress(Progress),
    Done(Loaded),
}

pub struct Loader {
    receiver: Receiver<Message>,
    pub progress: Progress,
    pub mode: Mode,
}

pub fn start(paths: Vec<PathBuf>, mode: Mode, ctx: Context) -> Loader {
    let (sender, receiver) = channel();
    let total = paths.len();
    thread::spawn(move || {
        let mut loaded = Vec::with_capacity(total);
        for (index, path) in paths.iter().enumerate() {
            loaded.push(load_held(path));
            if sender.send(Message::Progress(Progress { done: index + 1, total })).is_err() {
                return;
            }
            ctx.request_repaint();
        }
        if sender.send(Message::Done(loaded)).is_ok() {
            ctx.request_repaint();
        }
    });
    Loader { receiver, progress: Progress { done: 0, total }, mode }
}

impl Loader {
    pub fn poll(&mut self) -> Option<Loaded> {
        while let Ok(message) = self.receiver.try_recv() {
            match message {
                Message::Progress(progress) => self.progress = progress,
                Message::Done(loaded) => return Some(loaded),
            }
        }
        None
    }
}
