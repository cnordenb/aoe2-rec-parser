use std::path::PathBuf;

use aoe2_rec_parser::{Collection, Held, MAX_HELD, Selected, SteamId, player_card, players_csv, recordings_csv};
use eframe::egui::{self, Context, Key, KeyboardShortcut, Modifiers, ThemePreference, Ui};

use crate::dialogs::help::{self, Help};
use crate::dialogs::icons;
use crate::dialogs::open::{self, OpenFrom};
use crate::dialogs::options::{self, Options};
use crate::dialogs::profile::{self, Profile, Wanted};
use crate::dialogs::progress::Asked;
use crate::dialogs::report::{self, ReportWindow};
use crate::list::{self, Choice};
use crate::loader::{self, Loader};
use crate::steam_ids::SteamIds;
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
    open_from: OpenFrom,
    steam: SteamIds,
    report: ReportWindow,
    picked: Vec<u32>,
    notice: Option<String>,
    help: Help,
    external: Option<egui::TextureHandle>,
}

impl Window {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        cc.egui_ctx.set_theme(ThemePreference::System);
        let options = cc.storage.and_then(|storage| eframe::get_value(storage, eframe::APP_KEY)).unwrap_or_default();
        Self { options, external: Some(icons::external(&cc.egui_ctx)), ..Self::default() }
    }
}

fn dropped(ctx: &Context) -> Vec<PathBuf> {
    ctx.input(|input| input.raw.dropped_files.iter().map(|file| file.path().to_path_buf()).collect())
}

fn card(ui: &mut Ui, player: Option<&Selected>, steam: &mut SteamIds) -> bool {
    let profile = player.and_then(|player| player.profile_id);
    let steam = steam.of(profile, ui.ctx());
    ui.group(|ui| {
        ui.heading("Player");
        detail::pairs(ui, "player card", &player_card(player, &steam));
    });
    let button = ui.add_enabled(profile.is_some(), egui::Button::new("Report player"));
    button.on_hover_text("Report the selected player to the game's support.").clicked()
}

fn export(name: &str, text: String) -> Option<String> {
    let path = rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name(name).save_file()?;
    std::fs::write(&path, text).err().map(|error| format!("Could not save {}: {error}", path.display()))
}

fn progress_row(ui: &mut Ui, loader: &Loader) {
    ui.horizontal(|ui| {
        ui.spinner();
        ui.label(loader.progress.to_string());
        if loader.waiting() && ui.button("Cancel Fetch").on_hover_text("Stop fetching.").clicked() {
            loader.cancel();
        }
    });
}

impl Window {
    fn open(&mut self, ctx: &Context, paths: Vec<PathBuf>) {
        self.waiting.extend(paths);
        if !self.waiting.is_empty() && self.loader.is_none() {
            let (job, progress) = loader::parsing(std::mem::take(&mut self.waiting));
            self.loader = Some(loader::start(job, progress, self.options.mode, ctx.clone()));
        }
    }

    fn fetch(&mut self, ctx: &Context, wanted: Wanted) {
        self.held.start_fetch();
        let folder = match self.options.save_in.folder(&loader::downloads(), &loader::home()) {
            Ok(folder) => folder,
            Err(why) => return self.notice = Some(why),
        };
        let (job, progress) = profile::fetching(wanted, folder, self.options.auto_retry);
        self.loader = Some(loader::start(job, progress, self.options.mode, ctx.clone()));
    }

    fn receive(&mut self, ctx: &Context) {
        let Some(loader) = self.loader.as_mut() else { return };
        let Some(done) = loader.poll() else { return };
        let mode = loader.mode;
        self.loader = None;
        match done {
            Ok(batch) => {
                self.notice = (!batch.warnings.is_empty()).then(|| batch.warnings.join("\n"));
                self.held.take(batch, mode);
            }
            Err(why) => self.notice = Some(why),
        }
        self.open(ctx, Vec::new());
    }

    fn file_menu(&mut self, ui: &mut Ui) {
        if ui.button("Open").clicked() {
            self.open_from.open = true;
        }
        let fetch = ui.button("Fetch by profile ID");
        if fetch.on_hover_text("Fetch a player's recorded games by their profile ID.").clicked() {
            self.profile.open = true;
        }
        if ui.button("Export recordings").on_hover_text("Save the recording list as a CSV file.").clicked() {
            self.notice = export("recordings.csv", recordings_csv(&self.held.recordings));
        }
        if ui.button("Export players").on_hover_text("Save the players of the recordings as a CSV file.").clicked() {
            self.notice = export("players.csv", players_csv(&self.held.recordings));
        }
        if ui.button("Clear").on_hover_text("Remove every recording from the list.").clicked() {
            self.held.clear();
        }
        if ui.button("Exit").on_hover_text("Close the application.").clicked() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn help_menu(&mut self, ui: &mut Ui) {
        let Some(external) = &self.external else { return };
        ui.menu_button("Help", |ui| help::menu(ui, &mut self.help, external));
    }

    fn menu(&mut self, ui: &mut Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| self.file_menu(ui));
            let options = ui.button("Options");
            if options.on_hover_text("Choose where recordings are saved and how new ones are added.").clicked() {
                self.options_open = true;
            }
            self.help_menu(ui);
        });
    }

    fn dismiss_button(&mut self, ui: &mut Ui) {
        let shown = self.held.has_messages() || self.notice.is_some();
        if shown && ui.button("Dismiss errors").on_hover_text("Hide the error messages.").clicked() {
            self.held.dismiss();
            self.notice = None;
        }
    }

    fn messages(&mut self, ui: &mut Ui) {
        if let Some(loader) = &self.loader {
            progress_row(ui, loader);
        }
        self.dismiss_button(ui);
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
            Choice::RemoveTicked => self.held.remove_ticked(),
            Choice::Toggle(index) => return self.held.toggle(index),
            Choice::Select(index) => return self.held.select(index),
        }
        self.held.selected = None;
    }

    fn report_player(&mut self, ctx: &Context) {
        let Some(player) = self.held.player.clone() else { return };
        let steam = self.steam.of(player.profile_id, ctx);
        if let Some(violation) = report::show(ctx, &mut self.report, steam != SteamId::Looking) {
            let streak = player.profile_id.and_then(|profile| self.held.streaks.get(&profile)).copied();
            let held = self.held.recordings.clone();
            report::make(&mut self.report, Asked { held, player, steam, violation, streak }, ctx);
        }
    }

    fn detail_pane(&mut self, ui: &mut Ui, ctx: &Context) {
        let Some(held) = self.held.selected.and_then(|index| self.held.recordings.get(index)) else { return };
        let chosen = self.held.player.as_ref();
        let player = held.recording.players.iter().find(|player| chosen.is_some_and(|chosen| chosen.is(player)));
        let picked = player.map(|player| (player, self.steam.of(Selected::from(player).profile_id, ctx)));
        let mut clicked = None;
        egui::Panel::right("detail pane").resizable(true).default_size(560.0).show(ui, |ui| {
            clicked = detail::show(ui, &held.recording, picked);
        });
        let clicked = clicked.and_then(|number| held.recording.players.iter().find(|player| player.number == number));
        if let Some(player) = clicked.map(Selected::from) {
            self.held.pick(player);
        }
    }

    fn central(&mut self, ui: &mut Ui) {
        ui.label(HINT);
        self.messages(ui);
        let recordings: Vec<_> = self.held.recordings.iter().map(|held: &Held| &held.recording).collect();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| panel::show(ui, &recordings, &mut self.picked));
            self.report.open |= card(ui, self.held.player.as_ref(), &mut self.steam);
        });
        ui.separator();
        if let Some(choice) = list::show(ui, &self.held, self.held.selected) {
            self.choose(choice);
        }
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.open(&ctx, dropped(&ctx));
        if ctx.input_mut(|input| input.consume_shortcut(&OPEN)) {
            self.open_from.open = true;
        }
        self.receive(&ctx);
        egui::Panel::top("menu").show(ui, |ui| self.menu(ui));
        egui::Panel::bottom("footer bar").show(ui, |ui| ui.label(self.held.footer()));
        self.detail_pane(ui, &ctx);
        egui::CentralPanel::default().show(ui, |ui| self.central(ui));
        options::show(&ctx, &mut self.options_open, &mut self.options);
        if let Some(external) = &self.external {
            help::show(&ctx, &mut self.help, external);
        }
        self.report_player(&ctx);
        let chosen = open::show(&ctx, &mut self.open_from);
        self.open(&ctx, chosen);
        let idle = self.loader.is_none();
        let wanted = (&mut self.options.fetch_count, &mut self.options.fetch_kind);
        if let Some(wanted) = profile::show(&ctx, &mut self.profile, wanted, idle) {
            self.notice = None;
            self.fetch(&ctx, wanted);
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, &self.options);
    }
}
