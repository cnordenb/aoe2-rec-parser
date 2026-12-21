use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread;

use crate::{
    Batch, Collection, Failure, Mode, Net, Progress, Query, Request, Stage, Told, cancellable, fetch_match_data,
    load_held, played_last,
};
use eframe::egui::Context;

pub type Job = Box<dyn FnOnce(&mut dyn FnMut(Told), &AtomicBool) -> Done + Send>;

pub enum Done {
    Loaded(Batch),
    Asked(Option<String>),
}

enum Message {
    Told(Told),
    Done(Done),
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
    let shared = Arc::clone(&cancel);
    thread::spawn(move || {
        let mut report = |told| {
            sender.send(Message::Told(told)).ok();
            ctx.request_repaint();
        };
        let done = job(&mut report, &shared);
        sender.send(Message::Done(done)).ok();
        ctx.request_repaint();
    });
    Loader { receiver, progress, mode, cancel }
}

const AT_STARTUP: usize = 100;

pub fn startup(folder: PathBuf) -> (Job, Progress) {
    job_of(move || played_last(&folder, AT_STARTUP), AT_STARTUP)
}

pub fn parsing(paths: Vec<PathBuf>) -> (Job, Progress) {
    let total = paths.len();
    job_of(move || paths, total)
}

fn job_of(find: impl FnOnce() -> Vec<PathBuf> + Send + 'static, expected: usize) -> (Job, Progress) {
    let job: Job = Box::new(move |report, _| {
        let paths = find();
        let total = paths.len();
        let each = paths.iter().enumerate().map(|(index, path)| {
            let held = load_held(path);
            report(Told::Progress(Progress { stage: Stage::Parsing, done: index + 1, total }));
            held
        });
        Done::Loaded(Batch { loaded: each.collect(), ..Batch::default() })
    });
    (job, Progress { stage: Stage::Parsing, done: 0, total: expected })
}

pub fn sending<'a>(net: &'a Net, cancel: &'a AtomicBool) -> impl FnMut(&Request) -> Result<Vec<u8>, Failure> + 'a {
    cancellable(net.sending(|| !cancel.load(Ordering::Relaxed)), cancel)
}

pub fn woken(ctx: &Context) -> impl FnMut() -> bool + '_ {
    || {
        ctx.request_repaint();
        true
    }
}

pub fn asking(queries: Vec<Query>, net: Net) -> (Job, Progress) {
    let total = queries.len();
    let job: Job = Box::new(move |report, cancel| {
        Done::Asked(fetch_match_data(&queries, &mut sending(&net, cancel), report))
    });
    (job, Progress { stage: Stage::MatchData, done: 0, total })
}

impl Loader {
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    pub fn fetching(&self) -> bool {
        self.progress.stage != Stage::Parsing
    }

    pub fn poll(&mut self, held: &mut Collection) -> Option<Done> {
        while let Ok(message) = self.receiver.try_recv() {
            match message {
                Message::Told(Told::Progress(progress)) => self.progress = progress,
                Message::Told(Told::Fetched(arrived)) => held.arrive(*arrived),
                Message::Told(Told::Answered(path, verdict)) => held.answered(&path, &verdict),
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
