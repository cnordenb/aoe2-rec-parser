use aoe2_rec_parser::{Player, Recording, shown};
use eframe::egui::{self, Color32, Ui};

const PLAYER_HEADINGS: [&str; 8] = ["", "Colour", "Name", "Civilization", "Rating", "Profile ID", "APM", "Outcome"];

fn pairs(ui: &mut Ui, id: &str, rows: &[(&str, String)]) {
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

fn player_row(ui: &mut Ui, recording: &Recording, player: &Player) {
    swatch(ui, player);
    ui.label(shown(player.colour.map(|colour| colour.name)));
    ui.label(&player.name);
    ui.label(shown(player.civilization));
    ui.label(shown(player.rating));
    ui.label(shown(player.profile_id));
    ui.label(shown(recording.apm(player).map(|apm| format!("{apm:.0}"))));
    ui.label(shown(player.outcome));
    ui.end_row();
}

fn players(ui: &mut Ui, recording: &Recording) {
    egui::Grid::new("players").num_columns(PLAYER_HEADINGS.len()).striped(true).show(ui, |ui| {
        for (index, team) in recording.teams().iter().enumerate() {
            ui.strong(format!("Team {}", index + 1));
            ui.end_row();
            PLAYER_HEADINGS.iter().for_each(|heading| {
                ui.strong(*heading);
            });
            ui.end_row();
            team.iter().for_each(|player| player_row(ui, recording, player));
        }
    });
}

fn chat(ui: &mut Ui, recording: &Recording) {
    if recording.chat.is_empty() {
        ui.label("No chat.");
    }
    for message in &recording.chat {
        ui.label(message.to_string());
    }
}

pub fn show(ui: &mut Ui, recording: &Recording) {
    egui::ScrollArea::vertical().id_salt("detail pane").show(ui, |ui| {
        ui.heading("Match");
        let mut rows = vec![
            ("Date played", recording.played_at.to_string()),
            ("Length", recording.length.to_string()),
            ("Map", shown(recording.settings.map)),
            ("Game type", shown(recording.settings.game_type)),
            ("Team format", recording.team_format()),
            ("Ranked", String::from(recording.ranked_text())),
        ];
        rows.extend(recording.settings_shown());
        pairs(ui, "match", &rows);
        ui.separator();
        ui.heading("Players");
        players(ui, recording);
        ui.separator();
        ui.heading("Chat");
        chat(ui, recording);
    });
}
