use crate::{
    Arrangement, AutoRetry, Column, DateForm, Display, FetchCount, FetchKind, Global, Hours, Labels, Mode, RequestDelay,
    SaveIn, Time, Zone,
};
use eframe::egui::{self, Context};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub mode: Mode,
    pub fetch_count: FetchCount,
    pub fetch_kind: FetchKind,
    pub save_in: SaveIn,
    pub auto_retry: AutoRetry,
    pub delay_on: bool,
    #[serde(alias = "fetch_delay")]
    pub request_delay: RequestDelay,
    pub hidden: Vec<Column>,
    pub display: Display,
    pub arrangement: Arrangement,
    pub global: Global,
    pub duplicates: bool,
    pub startup: bool,
    pub match_data: bool,
    pub skip_compression: bool,
    pub account: Option<String>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            mode: Mode::default(),
            fetch_count: FetchCount::default(),
            fetch_kind: FetchKind::default(),
            save_in: SaveIn::default(),
            auto_retry: AutoRetry::default(),
            delay_on: false,
            request_delay: RequestDelay::default(),
            hidden: vec![Column::MatchId, Column::GameVersion],
            display: Display::default(),
            arrangement: Arrangement::default(),
            global: Global::default(),
            duplicates: false,
            startup: true,
            match_data: false,
            skip_compression: false,
            account: None,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    Global,
    #[default]
    Downloads,
    Table,
}

impl Options {
    pub fn delay(&self) -> u64 {
        if self.delay_on { u64::from(self.request_delay.get()) } else { 0 }
    }
}

fn delay(ui: &mut egui::Ui, on: &mut bool, delay: &mut RequestDelay) {
    ui.checkbox(on, "Wait between each API call");
    if *on {
        let mut seconds = delay.get();
        let unit = if seconds == 1 { " second" } else { " seconds" };
        ui.add(egui::Slider::new(&mut seconds, RequestDelay::LEAST..=RequestDelay::MOST).suffix(unit));
        *delay = RequestDelay::new(i64::from(seconds));
    }
}

fn save_in(ui: &mut egui::Ui, save_in: &mut SaveIn) {
    ui.label("Save fetched recordings in:");
    ui.radio_value(save_in, SaveIn::Local, "Local");
    custom(ui, save_in);
}

fn custom(ui: &mut egui::Ui, save_in: &mut SaveIn) {
    let chosen = if let SaveIn::Custom(folder) = save_in { Some(folder.display().to_string()) } else { None };
    if ui.radio(chosen.is_some(), "Custom").clicked() {
        *save_in = rfd::FileDialog::new().pick_folder().map_or_else(|| save_in.clone(), SaveIn::Custom);
    }
    chosen.into_iter().for_each(|folder| drop(ui.label(folder)));
}

fn downloads(ui: &mut egui::Ui, options: &mut Options) {
    ui.label("New recordings:");
    ui.radio_value(&mut options.mode, Mode::Replace, "Replace the recordings held");
    ui.radio_value(&mut options.mode, Mode::Add, "Add to the recordings held");
    ui.separator();
    save_in(ui, &mut options.save_in);
    ui.separator();
    ui.strong("Respecting API rate limits");
    ui.checkbox(&mut options.auto_retry.0, "Automatically wait and retry after HTTP 429");
    delay(ui, &mut options.delay_on, &mut options.request_delay);
}

fn tick(ui: &mut egui::Ui, hidden: &mut Vec<Column>, heading: (Column, Labels)) {
    let (column, labels) = heading;
    let mut shown = !hidden.contains(&column);
    if ui.checkbox(&mut shown, labels.text(column.heading())).changed() {
        hidden.retain(|other| *other != column);
        hidden.extend((!shown).then_some(column));
    }
}

fn columns(ui: &mut egui::Ui, hidden: &mut Vec<Column>, labels: Labels) {
    let (first, second) = Column::ALL.split_at(Column::ALL.len().div_ceil(2));
    egui::Grid::new("columns").num_columns(2).show(ui, |ui| {
        for (index, column) in first.iter().enumerate() {
            tick(ui, hidden, (*column, labels));
            second.get(index).into_iter().for_each(|column| tick(ui, hidden, (*column, labels)));
            ui.end_row();
        }
    });
}

fn time(ui: &mut egui::Ui, time: &mut Time) {
    ui.strong("Time");
    ui.horizontal(|ui| {
        ui.radio_value(&mut time.hours, Hours::TwentyFour, "24 hours");
        ui.radio_value(&mut time.hours, Hours::Twelve, "12 hours");
    });
    egui::ComboBox::from_label("Time zone").selected_text(time.zone.label()).show_ui(ui, |ui| {
        for zone in Zone::choices() {
            ui.selectable_value(&mut time.zone, zone, zone.label());
        }
    });
    let daylight = egui::Checkbox::new(&mut time.daylight, "Account for daylight savings");
    ui.add_enabled(time.zone.has_summer(), daylight);
    egui::ComboBox::from_label("Date").selected_text(time.date.label()).show_ui(ui, |ui| {
        for date in DateForm::ALL {
            ui.selectable_value(&mut time.date, date, date.label());
        }
    });
    ui.checkbox(&mut time.seconds, "Show seconds");
}

fn global(ui: &mut egui::Ui, options: &mut Options) {
    ui.strong("Startup");
    ui.checkbox(&mut options.startup, "Open local recs on app startup");
    ui.checkbox(&mut options.match_data, "Automatically fetch outcome data on loaded recs");
    ui.separator();
    let global = &mut options.global;
    time(ui, &mut global.time);
    ui.separator();
    ui.strong("UI");
    ui.horizontal(|ui| {
        ui.label("Labels");
        ui.radio_value(&mut global.labels, Labels::Brief, "Brief");
        ui.radio_value(&mut global.labels, Labels::Verbose, "Verbose");
    });
}

fn table(ui: &mut egui::Ui, options: &mut Options) {
    ui.strong("Columns");
    columns(ui, &mut options.hidden, options.global.labels);
    ui.separator();
    ui.strong("Display");
    egui::ComboBox::from_id_salt("display").selected_text(options.display.label()).show_ui(ui, |ui| {
        for display in Display::ALL {
            ui.selectable_value(&mut options.display, display, display.label());
        }
    });
    ui.separator();
    ui.checkbox(&mut options.duplicates, "Allow duplicate matches in the table");
}

pub fn show(ctx: &Context, open: &mut bool, options: &mut Options, tab: &mut Tab) {
    egui::Window::new("Options").open(open).resizable(false).collapsible(false).show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.selectable_value(tab, Tab::Global, "Global");
            ui.selectable_value(tab, Tab::Downloads, "Downloads");
            ui.selectable_value(tab, Tab::Table, "Table");
        });
        ui.separator();
        match tab {
            Tab::Global => global(ui, options),
            Tab::Downloads => downloads(ui, options),
            Tab::Table => table(ui, options),
        }
    });
}
