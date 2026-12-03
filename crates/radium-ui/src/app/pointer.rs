use iced::Point;

use super::App;
use crate::tokens::{CODE_ADVANCE, CODE_SIZE, LINE_FACTOR, SPACE_MEDIUM};

#[cfg(test)]
mod tests;

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the cell index is small, and a negative or NaN distance gives zero"
)]
fn cell(distance: f32, size: f32) -> usize {
    ((distance - SPACE_MEDIUM) / size).floor() as usize
}

pub(super) fn cell_at(position: Point) -> (usize, usize) {
    (
        cell(position.y, CODE_SIZE * LINE_FACTOR),
        cell(position.x, CODE_SIZE * CODE_ADVANCE),
    )
}

impl App {
    pub(super) fn click(&mut self) {
        let Some(position) = self.pointer else {
            return;
        };
        if self.minibuffer.is_some() {
            return;
        }
        if let Some(search) = self.search.take() {
            self.finish_search(&search);
        }
        let (row, column) = cell_at(position);
        let rope = self.current.buffer.document().rope();
        let line = self.top_line().saturating_add(row).min(rope.last_line());
        let offset = rope
            .offset_of_column(line, column)
            .or_else(|| rope.line_end(line))
            .unwrap_or(0);
        let _moved = self.current.buffer.goto(offset);
        self.follow_point();
    }
}
