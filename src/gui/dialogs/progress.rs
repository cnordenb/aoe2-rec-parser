use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use aoe2_rec_parser::{Held, Report, Selected, SteamId, Step, Streak, Violation, Written, make_in_steps};
use eframe::egui::{Color32, Context, Id, Modal, Ui};

use crate::loader::reports;

const SHOWN_FOR: f64 = 1.0;
const GREEN: Color32 = Color32::from_rgb(40, 170, 60);
const RED: Color32 = Color32::from_rgb(220, 50, 50);

pub struct Asked {
    pub held: Vec<Held>,
    pub player: Selected,
    pub steam: SteamId,
    pub violation: Violation,
    pub streak: Option<Streak>,
}

type Made = Result<(Report, Written), String>;

#[derive(Clone, Copy)]
struct Look {
    text: fn(Step) -> String,
    sign: Option<(Color32, &'static str)>,
    spinner: bool,
}

fn named(step: Step) -> String {
    step.name().to_owned()
}

const DONE: Look = Look { text: named, sign: Some((GREEN, "\u{2714}")), spinner: false };
const FAILED: Look = Look { text: named, sign: Some((RED, "\u{2716}")), spinner: false };
const WORKING: Look = Look { text: Step::working, sign: None, spinner: true };
const WAITING: Look = Look { text: Step::working, sign: None, spinner: false };

pub struct Making {
    receiver: Receiver<Option<Made>>,
    done: usize,
    failed: Option<String>,
    finished_at: Option<f64>,
}

pub fn start(asked: Asked, ctx: Context) -> Making {
    let (sender, receiver) = channel();
    thread::spawn(move || {
        let player = (&asked.player, &asked.steam);
        let mut done = |_| {
            sender.send(None).ok();
            ctx.request_repaint();
        };
        let made = make_in_steps(&asked.held, player, asked.violation, asked.streak.as_ref(), &reports(), &mut done);
        sender.send(Some(made)).ok();
        ctx.request_repaint();
    });
    Making { receiver, done: 0, failed: None, finished_at: None }
}

fn line(ui: &mut Ui, step: Step, look: Look) {
    ui.label((look.text)(step));
    look.sign.iter().for_each(|&(colour, sign)| {
        ui.colored_label(colour, sign);
    });
    look.spinner.then(|| ui.spinner());
}

impl Making {
    fn poll(&mut self, now: f64) -> Option<(Report, Written)> {
        let events: Vec<Option<Made>> = self.receiver.try_iter().collect();
        self.done += events.iter().filter(|event| event.is_none()).count();
        events.into_iter().flatten().next().and_then(|finished| self.finish(finished, now))
    }

    fn finish(&mut self, finished: Made, now: f64) -> Option<(Report, Written)> {
        match finished {
            Ok(made) => {
                self.finished_at = Some(now);
                Some(made)
            }
            Err(error) => {
                self.failed = Some(error);
                None
            }
        }
    }

    fn look(&self, index: usize) -> Look {
        let current = [WORKING, FAILED][usize::from(self.failed.is_some())];
        [DONE, current, WAITING][(index.cmp(&self.done) as i8 + 1) as usize]
    }

    fn lines(&self, ui: &mut Ui) -> bool {
        Step::ALL.into_iter().enumerate().for_each(|(index, step)| {
            ui.horizontal(|ui| line(ui, step, self.look(index)));
        });
        let Some(error) = &self.failed else { return false };
        ui.colored_label(RED, error);
        ui.button("Close").on_hover_text("Close this window.").clicked()
    }

    fn over(&self, ctx: &Context, now: f64) -> bool {
        let left = self.finished_at.map(|at| SHOWN_FOR - (now - at));
        let waiting = left.filter(|&left| left > 0.0);
        waiting.iter().for_each(|&left| ctx.request_repaint_after(Duration::from_secs_f64(left)));
        left.is_some() & waiting.is_none()
    }

    fn shown(&mut self, ctx: &Context) -> (Option<(Report, Written)>, bool) {
        let now = ctx.input(|input| input.time);
        let made = self.poll(now);
        let closed = Modal::new(Id::unique("report progress")).show(ctx, |ui| self.lines(ui)).inner;
        (made, closed | self.over(ctx, now))
    }
}

pub fn show(ctx: &Context, making: &mut Option<Making>) -> Option<(Report, Written)> {
    let (made, closing) = making.as_mut()?.shown(ctx);
    making.take_if(|_| closing);
    made
}
