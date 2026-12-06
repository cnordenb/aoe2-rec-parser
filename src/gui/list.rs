use aoe2_rec_parser::{Collection, Column};
use eframe::egui::{self, Ui};

pub enum Choice {
    Sort(Column),
    Remove(usize),
    Select(usize),
}

fn heading(ui: &mut Ui, column: Column, sorted: Option<(Column, bool)>) -> Option<Choice> {
    let arrow = match sorted {
        Some((by, true)) if by == column => " ▲",
        Some((by, false)) if by == column => " ▼",
        _ => "",
    };
    let clicked = ui.button(egui::RichText::new(format!("{}{arrow}", column.heading())).strong()).clicked();
    clicked.then_some(Choice::Sort(column))
}

pub fn show(ui: &mut Ui, held: &Collection, selected: Option<usize>) -> Option<Choice> {
    let mut choice = None;
    egui::ScrollArea::both().id_salt("recording list").show(ui, |ui| {
        egui::Grid::new("recordings").striped(true).num_columns(Column::ALL.len() + 1).show(ui, |ui| {
            for column in Column::ALL {
                choice = heading(ui, column, held.sorted()).or(choice.take());
            }
            ui.end_row();
            for (index, row) in held.recordings.iter().enumerate() {
                for column in Column::ALL {
                    let cell = ui.selectable_label(selected == Some(index), column.value(&row.recording));
                    if cell.clicked() {
                        choice = Some(Choice::Select(index));
                    }
                }
                if ui.button("Remove").clicked() {
                    choice = Some(Choice::Remove(index));
                }
                ui.end_row();
            }
        });
    });
    choice
}
