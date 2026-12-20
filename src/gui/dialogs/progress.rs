use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use crate::{Held, Packing, Report, Selected, SteamId, Step, Streak, Violation, Written, make_in_steps};
use eframe::egui::{Color32, Context, Id, Modal, Ui};

use crate::gui::loader::reports;

const SHOWN_FOR: f64 = 1.0;
const GREEN: Color32 = Color32::from_rgb(40, 170, 60);
const RED: Color32 = Color32::from_rgb(220, 50, 50);

pub struct Asked {
    pub held: Vec<Held>,
    pub player: Selected,
    pub steam: SteamId,
    pub violation: Violation,
    pub streak: Option<Streak>,
    pub skip: bool,
}

type Made = Result<(Report, Written), String>;

#[derive(Clone, Copy)]
struct Look {
    text: fn(Step, Packing) -> String,
    sign: Option<(Color32, &'static str)>,
    spinner: bool,
}

fn named(step: Step, packing: Packing) -> String {
    step.name_for(packing).to_owned()
}

enum Event {
    Done(Packing),
    Made(Made),
}

const DONE: Look = Look { text: named, sign: Some((GREEN, "\u{2714}")), spinner: false };
const FAILED: Look = Look { text: named, sign: Some((RED, "\u{2716}")), spinner: false };
const WORKING: Look = Look { text: Step::working_for, sign: None, spinner: true };
const WAITING: Look = Look { text: Step::working_for, sign: None, spinner: false };

pub struct Making {
    receiver: Receiver<Event>,
    done: usize,
    packing: Packing,
    failed: Option<String>,
    finished_at: Option<f64>,
}

pub fn start(asked: Asked, ctx: Context) -> Making {
    let (sender, receiver) = channel();
    thread::spawn(move || {
        let player = (&asked.player, &asked.steam);
        let mut done = |_, packing| {
            sender.send(Event::Done(packing)).ok();
            ctx.request_repaint();
        };
        let (violation, streak) = (asked.violation, asked.streak.as_ref());
        let made = make_in_steps(&asked.held, player, violation, streak, &reports(), asked.skip, &mut done);
        sender.send(Event::Made(made)).ok();
        ctx.request_repaint();
    });
    Making { receiver, done: 0, packing: Packing::Zipped, failed: None, finished_at: None }
}

fn line(ui: &mut Ui, step: Step, look: Look, packing: Packing) {
    ui.label((look.text)(step, packing));
    look.sign.iter().for_each(|&(colour, sign)| {
        ui.colored_label(colour, sign);
    });
    look.spinner.then(|| ui.spinner());
}

impl Making {
    fn poll(&mut self, now: f64) -> Option<(Report, Written)> {
        let mut made = None;
        for event in self.receiver.try_iter().collect::<Vec<Event>>() {
            match event {
                Event::Done(packing) => (self.done, self.packing) = (self.done + 1, packing),
                Event::Made(finished) => made = self.finish(finished, now),
            }
        }
        made
    }

    fn finish(&mut self, finished: Made, now: f64) -> Option<(Report, Written)> {
        self.finished_at = finished.is_ok().then_some(now).or(self.finished_at);
        finished.map_err(|error| self.failed = Some(error)).ok()
    }

    fn look(&self, index: usize) -> Look {
        let current = [WORKING, FAILED][usize::from(self.failed.is_some())];
        [DONE, current, WAITING][(index.cmp(&self.done) as i8 + 1) as usize]
    }

    fn lines(&self, ui: &mut Ui) -> bool {
        Step::ALL.into_iter().enumerate().for_each(|(index, step)| {
            ui.horizontal(|ui| line(ui, step, self.look(index), self.packing));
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
