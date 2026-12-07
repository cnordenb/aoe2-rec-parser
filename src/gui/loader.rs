use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread;

use aoe2_rec_parser::{Batch, Mode, Progress, Stage, load_held};
use eframe::egui::Context;

pub type Job = Box<dyn FnOnce(&mut dyn FnMut(Progress), &AtomicBool) -> Result<Batch, String> + Send>;

enum Message {
    Progress(Progress),
    Done(Result<Batch, String>),
}

pub struct Loader {
    receiver: Receiver<Message>,
    pub progress: Progress,
    pub mode: Mode,
    cancel: Arc<AtomicBool>,
}

pub fn start(job: Job, progress: Progress, mode: Mode, ctx: Context) -> Loader {
    let (sender, receiver) = channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let cancelled = Arc::clone(&cancel);
    thread::spawn(move || {
        let mut report = |progress| {
            sender.send(Message::Progress(progress)).ok();
            ctx.request_repaint();
        };
        let done = job(&mut report, &cancelled);
        sender.send(Message::Done(done)).ok();
        ctx.request_repaint();
    });
    Loader { receiver, progress, mode, cancel }
}

pub fn parsing(paths: Vec<PathBuf>) -> (Job, Progress) {
    let total = paths.len();
    let job: Job = Box::new(move |report, _| {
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
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    pub fn waiting(&self) -> bool {
        matches!(self.progress.stage, Stage::Retrying(_))
    }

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

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default())
}

pub fn downloads() -> PathBuf {
    beside_program("downloads")
}

pub fn reports() -> PathBuf {
    beside_program("reports")
}
