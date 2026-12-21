use crate::gui::dialogs::icons::Look;
use crate::gui::menus::row_menu;
use crate::{Arrange, Arrangement, Cell, Collection, Column, Held, Labels, Selected, TickBy};
use eframe::egui::{self, Align, CursorIcon, Layout, Rect, Response, Sense, TextureHandle, Ui, UiBuilder, Vec2};

pub enum Choice {
    Sort(Column),
    Remove(usize),
    Select(usize),
    Toggle(usize),
    RemoveTicked,
    Arrange(Arrange),
    TickBy(Column, usize, TickBy),
    ExportRaw(usize),
}

pub struct Table<'a> {
    pub columns: &'a [Column],
    pub look: Look<'a>,
    pub arrangement: &'a Arrangement,
    pub reveal: bool,
    pub external: &'a TextureHandle,
}

fn sized<R>(ui: &mut Ui, width: Option<f32>, add: impl FnOnce(&mut Ui) -> R) -> R {
    let Some(width) = width else { return add(ui) };
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, ui.spacing().interact_size.y), Sense::hover());
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(Layout::left_to_right(Align::Center)));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    add(&mut child)
}

fn heading(ui: &mut Ui, column: Column, sorted: Option<(Column, bool)>, labels: Labels) -> Response {
    let arrow = match sorted {
        Some((by, true)) if by == column => " ▲",
        Some((by, false)) if by == column => " ▼",
        _ => "",
    };
    let text = egui::RichText::new(format!("{}{arrow}", labels.text(column.heading()))).strong();
    let button = ui.add(egui::Button::new(text).sense(Sense::click_and_drag()));
    if button.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    }
    button.on_hover_text("Sort the list by this column.")
}

fn target(ui: &Ui, columns: &[Column], lefts: &[f32]) -> Option<Column> {
    let x = ui.input(|input| input.pointer.interact_pos())?.x;
    let index = lefts.iter().rposition(|left| *left <= x).unwrap_or(0);
    columns.get(index.min(columns.len().saturating_sub(1))).copied()
}

fn headings(ui: &mut Ui, held: &Collection, table: &Table) -> (Option<Choice>, Vec<f32>) {
    let (mut choice, mut dragged, mut lefts) = (None, None, Vec::new());
    ui.label("");
    for column in table.columns {
        lefts.push(ui.available_rect_before_wrap().left());
        let labels = table.look.global.labels;
        let button = sized(ui, table.arrangement.width(*column), |ui| heading(ui, *column, held.sorted(), labels));
        choice = button.clicked().then_some(Choice::Sort(*column)).or(choice);
        dragged = button.drag_stopped().then_some(*column).or(dragged);
    }
    lefts.push(ui.available_rect_before_wrap().left());
    ui.end_row();
    let dropped = dragged.and_then(|column| {
        let onto = target(ui, table.columns, &lefts).filter(|onto| *onto != column);
        onto.map(|onto| Choice::Arrange(Arrange::Move(column, onto)))
    });
    (dropped.or(choice), lefts)
}

fn borders(ui: &Ui, table: &Table, lefts: &[f32], rows: Rect) -> Option<Choice> {
    let gap = ui.spacing().item_spacing.x;
    let mut choice = None;
    for (index, column) in table.columns.iter().enumerate() {
        let right = lefts[index + 1] - gap;
        let grip = Rect::from_x_y_ranges(right..=right + gap, rows.y_range());
        let border = ui.interact(grip, ui.scope_id().with(("border", column.heading())), Sense::drag());
        if border.hovered() || border.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
            ui.painter().vline(grip.center().x, rows.y_range(), ui.visuals().widgets.active.fg_stroke);
        }
        if border.dragged() {
            let width = table.arrangement.width(*column).unwrap_or(right - lefts[index]);
            choice = Some(Choice::Arrange(Arrange::Widen(*column, width + border.drag_delta().x)));
        }
    }
    choice
}

fn tick(ui: &mut Ui, index: usize, ticked: bool) -> Option<Choice> {
    let mut value = ticked;
    let response = ui.add(egui::Checkbox::without_text(&mut value)).on_hover_text("Tick for Remove selected");
    response.clicked().then_some(Choice::Toggle(index))
}

fn cell(ui: &mut Ui, look: &mut Look, cell: Cell, selected: bool) -> Response {
    let (image, text) = look.parts(ui, cell);
    let Some(image) = image else { return ui.selectable_label(selected, text) };
    if text.is_empty() {
        return ui.add(egui::Button::selectable(selected, image));
    }
    let gap = (ui.spacing().item_spacing.x + ui.spacing().button_padding.x) / 2.0;
    ui.add(egui::Button::selectable(selected, (image, text)).gap(gap))
}

#[derive(Default)]
struct Clicked {
    column: Option<Column>,
    export: bool,
}

fn row(ui: &mut Ui, table: &mut Table, held: &Held, player: Option<&Selected>, selected: bool) -> Clicked {
    let mut clicked = Clicked::default();
    for column in table.columns {
        let value = table.look.global.cell(*column, &held.recording, player);
        let (look, awaited) = (&mut table.look, column.awaits(&held.recording));
        let draw = |ui: &mut Ui| if awaited { ui.spinner() } else { cell(ui, look, value, selected) };
        let drawn = sized(ui, table.arrangement.width(*column), draw);
        drawn.context_menu(|ui| clicked.export |= row_menu::show(ui, held, table.external));
        clicked.column = drawn.clicked().then_some(*column).or(clicked.column);
    }
    clicked
}

fn clicked(ui: &Ui, column: Column, index: usize) -> Choice {
    let (shift, ctrl) = ui.input(|input| (input.modifiers.shift, input.modifiers.command));
    TickBy::held(shift, ctrl).map_or(Choice::Select(index), |how| Choice::TickBy(column, index, how))
}

fn rows(ui: &mut Ui, held: &Collection, table: &mut Table) -> (Option<Choice>, Vec<f32>) {
    let (mut choice, lefts) = headings(ui, held, table);
    for index in held.shown() {
        let recording = &held.recordings[index];
        let selected = held.selected == Some(index);
        choice = tick(ui, index, recording.ticked).or(choice.take());
        let on_row = row(ui, table, recording, held.player.as_ref(), selected);
        choice = on_row.column.map(|column| clicked(ui, column, index)).or(choice.take());
        choice = on_row.export.then_some(Choice::ExportRaw(index)).or(choice.take());
        if selected && table.reveal {
            ui.scroll_to_cursor(Some(Align::Center));
        }
        if ui.button("Remove").on_hover_text("Remove this recording.").clicked() {
            choice = Some(Choice::Remove(index));
        }
        ui.end_row();
    }
    (choice, lefts)
}

pub fn show(ui: &mut Ui, held: &Collection, table: &mut Table) -> Option<Choice> {
    let button = ui.add_enabled(held.any_ticked(), egui::Button::new("Remove selected"));
    let remove = button.on_hover_text("Remove the ticked recordings.").clicked();
    let mut choice = remove.then_some(Choice::RemoveTicked);
    egui::ScrollArea::both().id_salt("recording list").show(ui, |ui| {
        let grid = egui::Grid::new("recordings").striped(true).num_columns(table.columns.len() + 2);
        let drawn = grid.show(ui, |ui| rows(ui, held, table));
        let (found, lefts) = drawn.inner;
        choice = borders(ui, table, &lefts, drawn.response.rect).or(found).or(choice.take());
    });
    choice
}
