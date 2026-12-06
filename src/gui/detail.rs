use aoe2_rec_parser::{Player, Recording, SteamId, player_card, shown, team_name};
use eframe::egui::{self, Color32, Ui};

const PLAYER_HEADINGS: [&str; 8] = ["", "Colour", "Name", "Civilization", "Rating", "Profile ID", "APM", "Outcome"];

pub fn pairs(ui: &mut Ui, id: &str, rows: &[(&str, String)]) {
    egui::Grid::new(id).num_columns(2).striped(true).show(ui, |ui| {
        for (label, value) in rows {
            ui.label(*label);
            ui.label(value);
            ui.end_row();
        }
    });
}

fn swatch(ui: &mut Ui, player: &Player) {
    let size = egui::vec2(14.0, 14.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    let fill = player.colour.map_or(Color32::TRANSPARENT, |c| Color32::from_rgb(c.rgb[0], c.rgb[1], c.rgb[2]));
    ui.painter().rect_filled(rect, 2.0, fill);
    response.on_hover_text(shown(player.colour.map(|colour| colour.name)));
}

fn player_row(ui: &mut Ui, recording: &Recording, player: &Player, picked: Option<u8>) -> Option<u8> {
    swatch(ui, player);
    ui.label(shown(player.colour.map(|colour| colour.name)));
    let name = ui.selectable_label(picked == Some(player.number), &player.name).clicked();
    ui.label(shown(player.civilization));
    ui.label(shown(player.rating));
    ui.label(shown(player.profile_id));
    ui.label(shown(recording.apm(player).map(|apm| format!("{apm:.0}"))));
    ui.label(shown(player.outcome));
    ui.end_row();
    name.then_some(player.number)
}

fn players(ui: &mut Ui, recording: &Recording, picked: Option<u8>) -> Option<u8> {
    let mut clicked = None;
    egui::Grid::new("players").num_columns(PLAYER_HEADINGS.len()).striped(true).show(ui, |ui| {
        for (index, team) in recording.teams().iter().enumerate() {
            ui.strong(team_name(index));
            ui.end_row();
            PLAYER_HEADINGS.iter().for_each(|heading| {
                ui.strong(*heading);
            });
            ui.end_row();
            for player in team {
                clicked = player_row(ui, recording, player, picked).or(clicked);
            }
        }
    });
    clicked
}

fn chat(ui: &mut Ui, recording: &Recording) {
    if recording.chat.is_empty() {
        ui.label("No chat.");
    }
    for message in &recording.chat {
        ui.label(message.to_string());
    }
}

pub fn show(ui: &mut Ui, recording: &Recording, picked: Option<(&Player, SteamId)>) -> Option<u8> {
    let mut clicked = None;
    egui::ScrollArea::vertical().id_salt("detail pane").show(ui, |ui| {
        ui.heading("Match");
        pairs(ui, "match", &recording.match_rows());
        ui.separator();
        ui.heading("Players");
        clicked = players(ui, recording, picked.map(|(player, _)| player.number));
        if let Some((player, steam)) = picked {
            ui.heading("Selected player");
            pairs(ui, "selected player", &player_card(Some(&player.into()), &steam));
        }
        ui.separator();
        ui.heading("Chat");
        chat(ui, recording);
    });
    clicked
}
