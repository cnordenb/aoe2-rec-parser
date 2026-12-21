use serde::{Deserialize, Serialize};

use crate::{Cell, Column};

const LABELS: [&str; 3] = ["Icons & labels", "Icons", "Labels"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arrange {
    Move(Column, Column),
    Widen(Column, f32),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Display {
    #[default]
    IconsAndLabels,
    Icons,
    Labels,
}

impl Display {
    pub const ALL: [Display; 3] = [Self::IconsAndLabels, Self::Icons, Self::Labels];

    pub fn label(self) -> &'static str {
        LABELS[self as usize]
    }

    pub fn of(self, cell: Cell) -> Cell {
        match (self, cell.icon) {
            (Self::Icons, Some(_)) => Cell { text: String::new(), ..cell },
            (Self::Labels, _) => Cell { icon: None, ..cell },
            _ => cell,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Arrangement {
    order: Vec<Column>,
    widths: Vec<(Column, f32)>,
}

impl Arrangement {
    pub const NARROWEST: f32 = 8.0;

    fn place(&self, column: Column) -> usize {
        let placed = self.order.iter().position(|other| *other == column);
        placed.unwrap_or(self.order.len() + column as usize)
    }

    pub fn arranged(&self, mut columns: Vec<Column>) -> Vec<Column> {
        columns.sort_by_key(|column| self.place(*column));
        columns
    }

    pub fn arrange(&mut self, change: Arrange) {
        match change {
            Arrange::Move(column, target) => self.move_to(column, target),
            Arrange::Widen(column, width) => self.widen(column, width),
        }
    }

    pub fn move_to(&mut self, column: Column, target: Column) {
        let mut order = self.arranged(Column::ALL.to_vec());
        let to = order.iter().position(|other| *other == target).unwrap_or(order.len());
        order.retain(|other| *other != column);
        order.insert(to.min(order.len()), column);
        self.order = order;
    }

    pub fn width(&self, column: Column) -> Option<f32> {
        self.widths.iter().find(|(other, _)| *other == column).map(|(_, width)| *width)
    }

    pub fn widen(&mut self, column: Column, width: f32) {
        self.widths.retain(|(other, _)| *other != column);
        self.widths.push((column, width.max(Self::NARROWEST)));
    }
}
