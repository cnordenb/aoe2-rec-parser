use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::thread;

use aoe2_rec_parser::{Batch, Mode, Progress, Stage, load_held};
use eframe::egui::Context;

pub type Job = Box<dyn FnOnce(&mut dyn FnMut(Progress)) -> Result<Batch, String> + Send>;

enum Message {
    Progress(Progress),
    Done(Result<Batch, String>),
}

pub struct Loader {
    receiver: Receiver<Message>,
    pub progress: Progress,
    pub mode: Mode,
}

pub fn start(job: Job, progress: Progress, mode: Mode, ctx: Context) -> Loader {
    let (sender, receiver) = channel();
    thread::spawn(move || {
        let mut report = |progress| {
            sender.send(Message::Progress(progress)).ok();
            ctx.request_repaint();
        };
        let done = job(&mut report);
        sender.send(Message::Done(done)).ok();
        ctx.request_repaint();
    });
    Loader { receiver, progress, mode }
}

pub fn parsing(paths: Vec<PathBuf>) -> (Job, Progress) {
    let total = paths.len();
    let job: Job = Box::new(move |report| {
        let each = paths.iter().enumerate().map(|(index, path)| {
            let held = load_held(path);
            report(Progress { stage: Stage::Parsing, done: index + 1, total });
            held
        });
        Ok(Batch { loaded: each.collect(), ..Batch::default() })
    });
    (job, Progress { stage: Stage::Parsing, done: 0, total })
}

impl Loader {
    pub fn poll(&mut self) -> Option<Result<Batch, String>> {
        while let Ok(message) = self.receiver.try_recv() {
            match message {
                Message::Progress(progress) => self.progress = progress,
                Message::Done(done) => return Some(done),
            }
        }
        None
    }
}

fn beside_program(name: &str) -> PathBuf {
    std::env::current_exe().unwrap_or_default().with_file_name(name)
}

pub fn downloads() -> PathBuf {
    beside_program("downloads")
}

pub fn reports() -> PathBuf {
    beside_program("reports")
}
