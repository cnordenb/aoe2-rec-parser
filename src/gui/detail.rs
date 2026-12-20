use crate::gui::dialogs::icons::Look;
use crate::{Icon, Labels, Player, Recording, SteamId, player_card, shown, team_name};
use eframe::egui::text::LayoutJob;
use eframe::egui::{self, Color32, TextFormat, TextStyle, Ui};

const PLAYER_HEADINGS: [&str; 8] = ["", "Colour", "Name", "Civilization", "Rating", "Profile ID", "APM", "Outcome"];

pub fn pairs(ui: &mut Ui, id: &str, rows: &[(&str, String)], labels: Labels) {
    egui::Grid::new(id).num_columns(2).striped(true).show(ui, |ui| {
        for (label, value) in rows {
            ui.label(*label);
            ui.label(labels.text(value));
            ui.end_row();
        }
    });
}

fn cells(ui: &mut Ui, recording: &Recording, look: &mut Look) {
    let rows = look.global.match_cells(recording);
    egui::Grid::new("match").num_columns(2).striped(true).show(ui, |ui| {
        for (label, cell) in rows {
            ui.label(label);
            if label == "Winner" && recording.awaits_winner() {
                ui.spinner();
            } else {
                look.value(ui, cell);
            }
            ui.end_row();
        }
    });
}

fn swatch(ui: &mut Ui, look: &mut Look, player: &Player) {
    let Some(colour) = player.colour else { return drop(ui.label("")) };
    let picture = Icon::of_colour(colour.name).map(|icon| look.image(ui, icon));
    let drawn = match picture {
        Some(picture) => ui.add(picture),
        None => ui.label(""),
    };
    drawn.on_hover_text(colour.name);
}

fn player_row(ui: &mut Ui, shown_as: &mut Shown, player: &Player, picked: Option<u8>) -> Option<u8> {
    let recording = shown_as.recording;
    let labels = shown_as.look.global.labels;
    swatch(ui, &mut shown_as.look, player);
    ui.label(labels.text(&shown(player.colour.map(|colour| colour.name))));
    let name = ui.selectable_label(picked == Some(player.number), &player.name).clicked();
    shown_as.look.value(ui, player.civilization_cell());
    ui.label(labels.text(&shown(player.rating)));
    ui.label(labels.text(&shown(player.profile_id)));
    ui.label(labels.text(&shown(recording.apm(player).map(|apm| format!("{apm:.0}")))));
    ui.label(labels.text(&shown(player.outcome)));
    ui.end_row();
    name.then_some(player.number)
}

fn players(ui: &mut Ui, shown_as: &mut Shown, picked: Option<u8>) -> Option<u8> {
    let mut clicked = None;
    let recording = shown_as.recording;
    egui::Grid::new("players").num_columns(PLAYER_HEADINGS.len()).striped(true).show(ui, |ui| {
        for (index, team) in recording.teams().iter().enumerate() {
            ui.strong(team_name(index));
            ui.end_row();
            PLAYER_HEADINGS.iter().for_each(|heading| {
                ui.strong(shown_as.look.global.labels.text(heading));
            });
            ui.end_row();
            for player in team {
                clicked = player_row(ui, shown_as, player, picked).or(clicked);
            }
        }
    });
    clicked
}

fn chat(ui: &mut Ui, recording: &Recording) {
    let lines = recording.chat_lines();
    if lines.is_empty() {
        ui.label("No chat.");
    }
    let (font, plain) = (TextStyle::Body.resolve(ui.style()), ui.visuals().text_color());
    for line in lines {
        let mut job = LayoutJob::default();
        for span in line {
            let colour = span.colour.map_or(plain, |[red, green, blue]| Color32::from_rgb(red, green, blue));
            job.append(&span.text, 0.0, TextFormat::simple(font.clone(), colour));
        }
        ui.label(job);
    }
}

pub struct Shown<'a> {
    pub recording: &'a Recording,
    pub look: Look<'a>,
}

pub fn show(ui: &mut Ui, mut shown_as: Shown, picked: Option<(&Player, SteamId)>) -> Option<u8> {
    let mut clicked = None;
    let recording = shown_as.recording;
    egui::ScrollArea::vertical().id_salt("detail pane").show(ui, |ui| {
        ui.heading("Match");
        cells(ui, recording, &mut shown_as.look);
        ui.separator();
        ui.heading("Players");
        clicked = players(ui, &mut shown_as, picked.map(|(player, _)| player.number));
        if let Some((player, steam)) = picked {
            ui.heading("Selected player");
            let labels = shown_as.look.global.labels;
            pairs(ui, "selected player", &player_card(Some(&player.into()), &steam), labels);
        }
        ui.separator();
        ui.heading("Chat");
        chat(ui, recording);
    });
    clicked
}
