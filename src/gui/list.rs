use aoe2_rec_parser::{Collection, Column};
use eframe::egui::{self, Ui};

pub enum Choice {
    Sort(Column),
    Remove(usize),
    Select(usize),
    Toggle(usize),
    RemoveTicked,
}

fn heading(ui: &mut Ui, column: Column, sorted: Option<(Column, bool)>) -> Option<Choice> {
    let arrow = match sorted {
        Some((by, true)) if by == column => " ▲",
        Some((by, false)) if by == column => " ▼",
        _ => "",
    };
    let button = ui.button(egui::RichText::new(format!("{}{arrow}", column.heading())).strong());
    button.on_hover_text("Sort the list by this column.").clicked().then_some(Choice::Sort(column))
}

fn tick(ui: &mut Ui, index: usize, ticked: bool) -> Option<Choice> {
    let mut value = ticked;
    let response = ui.add(egui::Checkbox::without_text(&mut value)).on_hover_text("Tick for Remove selected");
    response.clicked().then_some(Choice::Toggle(index))
}

pub fn show(ui: &mut Ui, held: &Collection, selected: Option<usize>) -> Option<Choice> {
    let button = ui.add_enabled(held.any_ticked(), egui::Button::new("Remove selected"));
    let remove = button.on_hover_text("Remove the ticked recordings.").clicked();
    let mut choice = remove.then_some(Choice::RemoveTicked);
    egui::ScrollArea::both().id_salt("recording list").show(ui, |ui| {
        egui::Grid::new("recordings").striped(true).num_columns(Column::ALL.len() + 2).show(ui, |ui| {
            ui.label("");
            for column in Column::ALL {
                choice = heading(ui, column, held.sorted()).or(choice.take());
            }
            ui.end_row();
            for (index, row) in held.recordings.iter().enumerate() {
                choice = tick(ui, index, row.ticked).or(choice.take());
                for column in Column::ALL {
                    let cell = ui.selectable_label(selected == Some(index), column.value(&row.recording));
                    if cell.clicked() {
                        choice = Some(Choice::Select(index));
                    }
                }
                if ui.button("Remove").on_hover_text("Remove this recording.").clicked() {
                    choice = Some(Choice::Remove(index));
                }
                ui.end_row();
            }
        });
    });
    choice
}
