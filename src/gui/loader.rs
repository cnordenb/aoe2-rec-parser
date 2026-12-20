use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread;

use crate::{Arrived, Batch, Mode, Progress, Stage, Told, load_held, played_last};
use eframe::egui::Context;

pub type Job = Box<dyn FnOnce(&mut dyn FnMut(Told), &Signals) -> Result<Batch, String> + Send>;

#[derive(Default)]
pub struct Signals {
    pub cancel: AtomicBool,
    pub delay: AtomicU64,
}

enum Message {
    Told(Told),
    Done(Result<Batch, String>),
}

pub struct Loader {
    receiver: Receiver<Message>,
    pub progress: Progress,
    pub mode: Mode,
    signals: Arc<Signals>,
}

pub fn start(job: Job, progress: Progress, mode: Mode, ctx: Context) -> Loader {
    let (sender, receiver) = channel();
    let signals = Arc::new(Signals::default());
    let shared = Arc::clone(&signals);
    thread::spawn(move || {
        let mut report = |told| {
            sender.send(Message::Told(told)).ok();
            ctx.request_repaint();
        };
        let done = job(&mut report, &shared);
        sender.send(Message::Done(done)).ok();
        ctx.request_repaint();
    });
    Loader { receiver, progress, mode, signals }
}

const AT_STARTUP: usize = 100;

pub fn startup(folder: PathBuf) -> (Job, Progress) {
    job_of(move || played_last(&folder, AT_STARTUP), false, AT_STARTUP)
}

pub fn parsing(paths: Vec<PathBuf>) -> (Job, Progress) {
    let total = paths.len();
    job_of(move || paths, true, total)
}

fn job_of(find: impl FnOnce() -> Vec<PathBuf> + Send + 'static, asking: bool, expected: usize) -> (Job, Progress) {
    let job: Job = Box::new(move |report, _| {
        let paths = find();
        let total = paths.len();
        let each = paths.iter().enumerate().map(|(index, path)| {
            let mut held = load_held(path);
            held.iter_mut().filter(|_| asking).for_each(crate::Held::await_site);
            report(Told::Progress(Progress { stage: Stage::Parsing, done: index + 1, total }));
            held
        });
        Ok(Batch { loaded: each.collect(), ..Batch::default() })
    });
    (job, Progress { stage: Stage::Parsing, done: 0, total: expected })
}

impl Loader {
    pub fn cancel(&self) {
        self.signals.cancel.store(true, Ordering::Relaxed);
    }

    pub fn pace(&self, seconds: u64) {
        self.signals.delay.store(seconds, Ordering::Relaxed);
    }

    pub fn fetching(&self) -> bool {
        self.progress.stage != Stage::Parsing
    }

    pub fn poll(&mut self, arrive: &mut dyn FnMut(Arrived)) -> Option<Result<Batch, String>> {
        while let Ok(message) = self.receiver.try_recv() {
            match message {
                Message::Told(Told::Progress(progress)) => self.progress = progress,
                Message::Told(Told::Fetched(arrived)) => arrive(*arrived),
                Message::Told(Told::Before(_)) => {}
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

pub fn reports() -> PathBuf {
    beside_program("reports")
}
