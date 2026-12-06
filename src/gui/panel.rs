use aoe2_rec_parser::{Averages, Recording, averages, pickable, shown};
use eframe::egui::{self, Ui};

fn percent(rate: Option<f64>) -> String {
    shown(rate.map(|rate| format!("{:.0}%", rate * 100.0)))
}

fn whole(value: Option<f64>) -> String {
    shown(value.map(|value| format!("{value:.0}")))
}

fn picker(ui: &mut Ui, recordings: &[&Recording], picked: &mut Vec<u32>) {
    egui::ComboBox::from_label("Pick players").selected_text(format!("{} picked", picked.len())).show_ui(ui, |ui| {
        for (profile, name) in pickable(recordings) {
            let mut on = picked.contains(&profile);
            if ui.checkbox(&mut on, name).changed() {
                picked.retain(|p| *p != profile);
                if on {
                    picked.push(profile);
                }
            }
        }
    });
}

fn table(ui: &mut Ui, found: &Averages) {
    egui::Grid::new("averages").num_columns(3).striped(true).show(ui, |ui| {
        ui.label("Mean length");
        ui.label(found.mean_length.to_string());
        ui.end_row();
        if let Some(pooled) = found.pooled_apm {
            ui.label("Pooled APM");
            ui.label(format!("{pooled:.0}"));
            ui.end_row();
        }
        if !found.chosen.is_empty() {
            ui.strong("Player");
            ui.strong("Mean APM");
            ui.strong("Win rate");
            ui.end_row();
        }
        for chosen in &found.chosen {
            ui.label(&chosen.name);
            ui.label(whole(chosen.mean_apm));
            ui.label(percent(chosen.win_rate));
            ui.end_row();
        }
    });
}

pub fn show(ui: &mut Ui, recordings: &[&Recording], picked: &mut Vec<u32>) {
    let Some(found) = averages(recordings, picked) else { return };
    ui.heading("Averages");
    table(ui, &found);
    picker(ui, recordings, picked);
    ui.separator();
}
