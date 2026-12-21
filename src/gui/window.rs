use std::path::PathBuf;

use crate::{
    Batch, Collection, Column, Icon, MAX_HELD, Mode, Net, RawExport, Recording, Selected, SteamId, player_card,
    players_csv, recordings_csv,
};
use eframe::egui::{self, Context, Key, KeyboardShortcut, Modifiers, ThemePreference, Ui};

use crate::gui::dialogs::help::{self, Help};
use crate::gui::dialogs::icons::{self, Look, Pictures};
use crate::gui::dialogs::open::{self, OpenFrom};
use crate::gui::dialogs::options::{self, Options, Tab};
use crate::gui::dialogs::profile::{self, Profile, Wanted};
use crate::gui::dialogs::progress::Asked;
use crate::gui::dialogs::report::{self, About, ReportWindow};
use crate::gui::filters::length_window::{self, FilterWindow};
use crate::gui::list::{self, Choice};
use crate::gui::loader::{self, Done, Loader};
use crate::gui::starting::startup::{self, Startup};
use crate::gui::steam_ids::SteamIds;
use crate::gui::{detail, panel};

const OPEN: KeyboardShortcut = KeyboardShortcut::new(Modifiers::CTRL, Key::O);
const SEARCH_WIDTH: f32 = 220.0;
const HINT: &str = "Drop .aoe2record files here, or choose File > Open (Ctrl+O).";

#[derive(Default)]
pub struct Window {
    held: Collection,
    options: Options,
    options_open: bool,
    options_tab: Tab,
    pictures: Pictures,
    reveal: bool,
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
    filter: FilterWindow,
    net: Net,
    home: Option<PathBuf>,
    startup: Startup,
}

impl Window {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        cc.egui_ctx.set_theme(ThemePreference::System);
        let options = cc.storage.and_then(|storage| eframe::get_value(storage, eframe::APP_KEY)).unwrap_or_default();
        Self { external: Some(icons::external(&cc.egui_ctx)), startup: Startup::pending(), ..Self::with(options) }
    }

    pub fn with(options: Options) -> Self {
        Self { options, ..Self::default() }
    }

    pub fn on(self, net: Net) -> Self {
        Self { net, ..self }
    }

    pub fn starting_in(self, home: PathBuf) -> Self {
        Self { home: Some(home), startup: Startup::pending(), ..self }
    }

    fn home(&self) -> PathBuf {
        self.home.clone().unwrap_or_else(loader::home)
    }

    fn start_up(&mut self, ctx: &Context) {
        let home = self.home();
        if let Some(folder) = startup::show(ctx, &mut self.startup, &home, &mut self.options, &self.net) {
            let (job, progress) = loader::startup(folder);
            self.loader = Some(loader::start(job, progress, self.options.mode, ctx.clone()));
        }
    }

    fn fetch_data(&mut self, ctx: &Context) {
        let due = if self.loader.is_none() { self.held.due() } else { Vec::new() };
        if !due.is_empty() {
            let (job, progress) = loader::asking(due, self.net.clone());
            self.loader = Some(loader::start(job, progress, self.options.mode, ctx.clone()));
        }
    }
}

fn noticed(lines: &[String]) -> Option<String> {
    (!lines.is_empty()).then(|| lines.join("\n"))
}

fn dropped(ctx: &Context) -> Vec<PathBuf> {
    ctx.input(|input| input.raw.dropped_files.iter().map(|file| file.path().to_path_buf()).collect())
}

fn report_button(ui: &mut Ui, look: &mut Look, enabled: bool) -> bool {
    let before = ui.ctx().read_response(ui.next_auto_id());
    let hovered = before.as_ref().is_some_and(|response| response.hovered());
    let pressed = before.is_some_and(|response| response.is_pointer_button_down_on());
    let image = look.image(ui, Icon::of_report(hovered, pressed));
    let button = ui.add_enabled(enabled, egui::Button::new((image, "Report player")));
    button.on_hover_text("Report the selected player to the game's support.").clicked()
}

fn drops_button(ui: &mut Ui, held: &mut Collection) {
    let check = ui.add_enabled(!held.awaits(), egui::Button::new("Check for drops"));
    if check.on_hover_text("Ask ageofempires.com about each match whose drop or winner is not known.").clicked() {
        held.check_drops();
    }
}

fn search_row(ui: &mut Ui, held: &mut Collection, filter: &mut bool, drops: bool) {
    let bar = egui::TextEdit::singleline(&mut held.search).id(egui::Id::unique("search bar"));
    ui.add(bar.hint_text("Search").desired_width(SEARCH_WIDTH));
    *filter |= ui.button("Filter").on_hover_text("Show recordings by their game length.").clicked();
    if drops {
        drops_button(ui, held);
    }
}

fn card(ui: &mut Ui, held: &mut Collection, steam: &SteamId, look: &mut Look, tools: (&mut bool, bool)) -> bool {
    ui.vertical(|ui| {
        ui.group(|ui| {
            ui.heading("Player");
            detail::pairs(ui, "player card", &player_card(held.player.as_ref(), steam), look.global.labels);
        });
        ui.horizontal(|ui| search_row(ui, held, tools.0, tools.1));
    });
    let profile = held.player.as_ref().and_then(|player| player.profile_id);
    report_button(ui, look, profile.is_some())
}

fn export(name: &str, text: String) -> Option<String> {
    let path = rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name(name).save_file()?;
    std::fs::write(&path, text).err().map(|error| format!("Could not save {}: {error}", path.display()))
}

fn save_raw(export: RawExport) -> Option<String> {
    let path = rfd::FileDialog::new().add_filter("Text", &["txt"]).set_file_name(&export.name).save_file()?;
    export.save(&path).err()
}

type Action = fn(&mut Window, &Ui);

struct Item {
    label: &'static str,
    tooltip: Option<&'static str>,
    enabled: fn(&Window) -> bool,
    action: Action,
}

impl Item {
    fn clicked(&self, ui: &mut Ui, enabled: bool) -> bool {
        let button = ui.add_enabled(enabled, egui::Button::new(self.label));
        self.tooltip.map_or(button.clone(), |tooltip| button.on_hover_text(tooltip)).clicked()
    }
}

const FILE_ITEMS: [Item; 6] = [
    Item {
        label: "Open",
        tooltip: None,
        enabled: |_| true,
        action: |window, _| window.open_from.open = true,
    },
    Item {
        label: "Fetch by profile ID",
        tooltip: Some("Fetch a player's recorded games by their profile ID."),
        enabled: |_| true,
        action: |window, _| window.profile.open = true,
    },
    Item {
        label: "Export recordings",
        tooltip: Some("Save the recording list as a CSV file."),
        enabled: |_| true,
        action: |window, _| window.notice = export("recordings.csv", recordings_csv(&window.held.recordings)),
    },
    Item {
        label: "Export players",
        tooltip: Some("Save the players of the recordings as a CSV file."),
        enabled: |_| true,
        action: |window, _| window.notice = export("players.csv", players_csv(&window.held.recordings)),
    },
    Item {
        label: "Clear",
        tooltip: Some("Remove every recording from the list."),
        enabled: |_| true,
        action: |window, _| window.held.clear(),
    },
    Item {
        label: "Exit",
        tooltip: Some("Close the application."),
        enabled: |_| true,
        action: |_, ui| ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
    },
];

fn progress_row(ui: &mut Ui, loader: Option<&Loader>, retrying: Option<String>) {
    let Some(text) = retrying.or(loader.map(|loader| loader.progress.to_string())) else { return };
    ui.horizontal(|ui| {
        ui.spinner();
        ui.label(text);
        let fetching = loader.filter(|loader| loader.fetching());
        if fetching.is_some() && ui.button("Cancel Fetch").on_hover_text("Stop fetching.").clicked() {
            fetching.into_iter().for_each(Loader::cancel);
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
        self.held.player = None;
        let savegame = crate::savegame_of(&self.home(), self.options.account.as_deref());
        let folder = self.options.save_in.folder(savegame);
        self.notice = folder.as_ref().err().cloned();
        if let Ok(folder) = folder {
            self.held.start_fetch(self.options.mode);
            let (job, progress) = profile::fetching(wanted, folder, self.net.clone());
            self.loader = Some(loader::start(job, progress, self.options.mode, ctx.clone()));
        }
    }

    fn loaded(&mut self, batch: Batch, mode: Mode) {
        self.notice = noticed(&batch.warnings);
        let paths = batch.paths();
        self.held.take(batch, mode);
        if self.options.match_data {
            self.held.await_batch(&paths);
        }
    }

    fn asked(&mut self, stopped: Option<String>) {
        self.held.release();
        let notices: Vec<String> = self.notice.take().into_iter().chain(stopped).collect();
        self.notice = noticed(&notices);
    }

    fn receive(&mut self, ctx: &Context) {
        let Some(loader) = self.loader.as_mut() else { return };
        let Some(done) = loader.poll(&mut self.held) else { return };
        let mode = loader.mode;
        self.loader = None;
        match done {
            Done::Loaded(batch) => self.loaded(batch, mode),
            Done::Asked(stopped) => self.asked(stopped),
        }
        self.open(ctx, Vec::new());
    }

    fn file_menu(&mut self, ui: &mut Ui) {
        let clicked = FILE_ITEMS.iter().filter(|item| item.clicked(ui, (item.enabled)(self)));
        let clicked: Vec<Action> = clicked.map(|item| item.action).collect();
        clicked.into_iter().for_each(|action| action(self, ui));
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
                self.options_tab = Tab::Downloads;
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
        progress_row(ui, self.loader.as_ref(), self.net.gate.retrying());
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

    fn browse(&mut self, ctx: &Context) {
        let busy = self.options_open || self.profile.open || self.report.open || self.open_from.open;
        if busy || ctx.egui_wants_keyboard_input() {
            return;
        }
        for (key, down) in [(Key::ArrowDown, true), (Key::ArrowUp, false)] {
            if ctx.input(|input| input.key_pressed(key)) {
                self.held.step(down);
                self.reveal = true;
            }
        }
    }

    fn choose(&mut self, choice: Choice) {
        match choice {
            Choice::Sort(column) => self.held.sort(column),
            Choice::Remove(index) => self.held.remove(index),
            Choice::RemoveTicked => self.held.remove_ticked(),
            Choice::Arrange(change) => return self.options.arrangement.arrange(change),
            Choice::TickBy(column, index, how) => return self.held.tick_by(column, index, how),
            Choice::Toggle(index) => return self.held.toggle(index),
            Choice::Select(index) => return self.held.select(index),
            Choice::ExportRaw(index) => return self.notice = self.held.raw_export(index).and_then(save_raw),
        }
        self.held.selected = None;
    }

    fn report_player(&mut self, ctx: &Context) {
        let Some(player) = self.held.player.clone() else { return };
        let steam = self.steam.of(player.profile_id, ctx, &self.net);
        let about = About { held: &self.held.recordings, player: &player, ready: steam != SteamId::Looking };
        let skip = &mut self.options.skip_compression;
        if let Some(violation) = report::show(ctx, &mut self.report, &about, skip) {
            let streak = player.profile_id.and_then(|profile| self.held.streaks.get(&profile)).copied();
            let held = self.report.quoted.applied(self.held.recordings.clone());
            let skip = self.options.skip_compression;
            report::make(&mut self.report, Asked { held, player, steam, violation, streak, skip }, ctx);
        }
    }

    fn detail_pane(&mut self, ui: &mut Ui, ctx: &Context) {
        let Some(held) = self.held.selected.and_then(|index| self.held.recordings.get(index)) else { return };
        let chosen = self.held.player.as_ref();
        let player = held.recording.players.iter().find(|player| chosen.is_some_and(|chosen| chosen.is(player)));
        let picked = player.map(|player| (player, self.steam.of(Selected::from(player).profile_id, ctx, &self.net)));
        let mut clicked = None;
        egui::Panel::right("detail pane").resizable(true).default_size(560.0).show(ui, |ui| {
            let (display, global) = (self.options.display, self.options.global);
            let look = Look { pictures: &mut self.pictures, display, global };
            clicked = detail::show(ui, detail::Shown { recording: &held.recording, look }, picked);
        });
        let clicked = clicked.and_then(|number| held.recording.players.iter().find(|player| player.number == number));
        if let Some(player) = clicked.map(Selected::from) {
            self.held.pick(player);
        }
    }

    fn central(&mut self, ui: &mut Ui) {
        ui.label(HINT);
        self.messages(ui);
        self.held.unselect_hidden();
        let (display, global) = (self.options.display, self.options.global);
        let mut look = Look { pictures: &mut self.pictures, display, global };
        let profile = self.held.player.as_ref().and_then(|player| player.profile_id);
        let steam = self.steam.of(profile, ui.ctx(), &self.net);
        let tools = (&mut self.filter.open, !self.options.match_data);
        ui.horizontal_top(|ui| {
            let shown = self.held.shown();
            let held = &self.held.recordings;
            let recordings: Vec<&Recording> = shown.iter().map(|index| &held[*index].recording).collect();
            ui.vertical(|ui| panel::show(ui, &recordings, &mut self.picked, global.labels));
            self.report.open |= card(ui, &mut self.held, &steam, &mut look, tools);
        });
        ui.separator();
        let arrangement = &self.options.arrangement;
        let columns = arrangement.arranged(Column::shown(self.held.player.is_some(), &self.options.hidden));
        let reveal = std::mem::take(&mut self.reveal);
        let external = &*self.external.get_or_insert_with(|| icons::external(ui.ctx()));
        let mut table = list::Table { columns: &columns, look, arrangement, reveal, external };
        if let Some(choice) = list::show(ui, &self.held, &mut table) {
            self.choose(choice);
        }
    }
}

impl Window {
    pub fn draw(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.held.single = !self.options.duplicates;
        self.net.gate.set(self.options.auto_retry, self.options.delay());
        self.start_up(&ctx);
        (self.open_from.home, self.open_from.account) = (self.home(), self.options.account.clone());
        self.open(&ctx, dropped(&ctx));
        if ctx.input_mut(|input| input.consume_shortcut(&OPEN)) {
            self.open_from.open = true;
        }
        self.receive(&ctx);
        self.fetch_data(&ctx);
        self.browse(&ctx);
        egui::Panel::top("menu").show(ui, |ui| self.menu(ui));
        egui::Panel::bottom("footer bar").show(ui, |ui| ui.label(self.held.footer()));
        self.detail_pane(ui, &ctx);
        egui::CentralPanel::default().show(ui, |ui| self.central(ui));
        options::show(&ctx, &mut self.options_open, &mut self.options, &mut self.options_tab);
        if let Some(external) = &self.external {
            help::show(&ctx, &mut self.help, external);
        }
        self.report_player(&ctx);
        length_window::show(&ctx, &mut self.filter, &mut self.held.length);
        let chosen = open::show(&ctx, &mut self.open_from);
        self.open(&ctx, chosen);
        let idle = self.loader.is_none();
        let wanted = (&mut self.options.fetch_count, &mut self.options.fetch_kind);
        if let Some(wanted) = profile::show(&ctx, &mut self.profile, wanted, idle) {
            self.notice = None;
            self.fetch(&ctx, wanted);
        }
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, &self.options);
    }
}
