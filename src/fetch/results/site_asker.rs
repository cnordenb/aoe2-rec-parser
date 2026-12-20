use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use super::match_result::{Query, Verdict};
use crate::fetch::fetching::{Failure, Request};
use crate::fetch::http::getter;

pub type Asks = Box<dyn FnMut(&Request) -> Result<Vec<u8>, Failure> + Send>;
pub type Wake = Box<dyn Fn() + Send>;

type Answer = (PathBuf, Verdict);

pub struct Asker {
    make: fn() -> Asks,
    pending: HashSet<PathBuf>,
    worker: Option<(Sender<Query>, Receiver<Answer>)>,
}

impl Default for Asker {
    fn default() -> Self {
        Self::with(|| Box::new(getter()))
    }
}

fn work(mut ask: Asks, wake: Wake) -> (Sender<Query>, Receiver<Answer>) {
    let (queries, asked) = channel::<Query>();
    let (answers, answered) = channel();
    thread::spawn(move || {
        for query in asked {
            let verdict = query.ask(&mut ask);
            answers.send((query.path, verdict)).ok();
            wake();
        }
    });
    (queries, answered)
}

impl Asker {
    pub fn with(make: fn() -> Asks) -> Self {
        Self { make, pending: HashSet::new(), worker: None }
    }

    pub fn make(&self) -> fn() -> Asks {
        self.make
    }

    pub fn ask(&mut self, queries: Vec<Query>, wake: &dyn Fn() -> Wake) {
        for query in queries {
            if self.pending.insert(query.path.clone()) {
                let make = self.make;
                let (sender, _) = self.worker.get_or_insert_with(|| work(make(), wake()));
                sender.send(query).ok();
            }
        }
    }

    pub fn answers(&mut self) -> Vec<Answer> {
        let answers: Vec<Answer> = self.worker.iter().flat_map(|(_, answered)| answered.try_iter()).collect();
        self.pending.retain(|path| !answers.iter().any(|(answered, _)| answered == path));
        answers
    }
}
