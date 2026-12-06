use std::path::PathBuf;

use aoe2_rec_parser::{Collection, Held, MAX_HELD, players_csv, recordings_csv};
use eframe::egui::{self, Context, Key, KeyboardShortcut, Modifiers, ThemePreference, Ui};

use crate::dialogs::options::{self, Options};
use crate::dialogs::profile::{self, Profile};
use crate::list::{self, Choice};
use crate::loader::{self, Loader};
use crate::{detail, panel};

const OPEN: KeyboardShortcut = KeyboardShortcut::new(Modifiers::CTRL, Key::O);
const HINT: &str = "Drop .aoe2record files here, or choose File > Open (Ctrl+O).";

#[derive(Default)]
pub struct Window {
    held: Collection,
    options: Options,
    options_open: bool,
    profile: Profile,
    loader: Option<Loader>,
    waiting: Vec<PathBuf>,
    selected: Option<usize>,
    picked: Vec<u32>,
    notice: Option<String>,
}

impl Window {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        cc.egui_ctx.set_theme(ThemePreference::System);
        let options = cc.storage.and_then(|storage| eframe::get_value(storage, eframe::APP_KEY)).unwrap_or_default();
        Self { options, ..Self::default() }
    }
}

fn dropped(ctx: &Context) -> Vec<PathBuf> {
    ctx.input(|input| input.raw.dropped_files.iter().map(|file| file.path().to_path_buf()).collect())
}

fn chosen() -> Vec<PathBuf> {
    let dialog = rfd::FileDialog::new().add_filter("Recorded game", &["aoe2record"]);
    dialog.pick_files().unwrap_or_default()
}

fn export(name: &str, text: String) -> Option<String> {
    let path = rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name(name).save_file()?;
    std::fs::write(&path, text).err().map(|error| format!("Could not save {}: {error}", path.display()))
}

impl Window {
    fn open(&mut self, ctx: &Context, paths: Vec<PathBuf>) {
        self.waiting.extend(paths);
        if !self.waiting.is_empty() && self.loader.is_none() {
            let (job, progress) = loader::parsing(std::mem::take(&mut self.waiting));
            self.loader = Some(loader::start(job, progress, self.options.mode, ctx.clone()));
        }
    }

    fn fetch(&mut self, ctx: &Context, id: u32) {
        let (job, progress) = profile::fetching(id);
        self.loader = Some(loader::start(job, progress, self.options.mode, ctx.clone()));
    }

    fn receive(&mut self, ctx: &Context) {
        let Some(loader) = self.loader.as_mut() else { return };
        let Some(done) = loader.poll() else { return };
        let mode = loader.mode;
        self.loader = None;
        match done {
            Ok(loaded) => self.held.accept(loaded, mode),
            Err(why) => self.notice = Some(why),
        }
        self.selected = None;
        self.open(ctx, Vec::new());
    }

    fn file_menu(&mut self, ui: &mut Ui) {
        if ui.button("Open").clicked() {
            self.open(&ui.ctx().clone(), chosen());
        }
        if ui.button("Fetch by profile ID").clicked() {
            self.profile.open = true;
        }
        if ui.button("Export recordings").clicked() {
            self.notice = export("recordings.csv", recordings_csv(&self.held.recordings));
        }
        if ui.button("Export players").clicked() {
            self.notice = export("players.csv", players_csv(&self.held.recordings));
        }
        if ui.button("Clear").clicked() {
            self.held.clear();
            self.selected = None;
        }
        if ui.button("Exit").clicked() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn menu(&mut self, ui: &mut Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| self.file_menu(ui));
            if ui.button("Options").clicked() {
                self.options_open = true;
            }
        });
    }

    fn messages(&self, ui: &mut Ui) {
        if let Some(loader) = &self.loader {
            ui.label(loader.progress.to_string());
        }
        let error = ui.visuals().error_fg_color;
        self.held.errors.iter().for_each(|e| {
            ui.colored_label(error, format!("Could not load {e}"));
        });
        if !self.held.skipped.is_empty() {
            let skipped = self.held.skipped.join(", ");
            ui.colored_label(ui.visuals().warn_fg_color, format!("Skipped, as at most {MAX_HELD} are held: {skipped}"));
        }
        if let Some(notice) = &self.notice {
            ui.colored_label(error, notice);
        }
    }

    fn choose(&mut self, choice: Choice) {
        match choice {
            Choice::Sort(column) => self.held.sort(column),
            Choice::Remove(index) => self.held.remove(index),
            Choice::Select(index) => {
                self.selected = Some(index);
                return;
            }
        }
        self.selected = None;
    }

    fn central(&mut self, ui: &mut Ui) {
        ui.label(HINT);
        self.messages(ui);
        let recordings: Vec<_> = self.held.recordings.iter().map(|held: &Held| &held.recording).collect();
        panel::show(ui, &recordings, &mut self.picked);
        if let Some(choice) = list::show(ui, &self.held, self.selected) {
            self.choose(choice);
        }
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.open(&ctx, dropped(&ctx));
        if ctx.input_mut(|input| input.consume_shortcut(&OPEN)) {
            self.open(&ctx, chosen());
        }
        self.receive(&ctx);
        egui::Panel::top("menu").show(ui, |ui| self.menu(ui));
        let selected = self.selected.and_then(|index| self.held.recordings.get(index));
        if let Some(held) = selected {
            egui::Panel::right("detail pane").resizable(true).default_size(560.0).show(ui, |ui| {
                detail::show(ui, &held.recording);
            });
        }
        egui::CentralPanel::default().show(ui, |ui| self.central(ui));
        options::show(&ctx, &mut self.options_open, &mut self.options);
        let idle = self.loader.is_none();
        if let Some(id) = profile::show(&ctx, &mut self.profile, idle) {
            self.notice = None;
            self.fetch(&ctx, id);
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, &self.options);
    }
}
