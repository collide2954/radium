use iced::{Event, Point, event, mouse, window};

use super::{App, Message};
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

#[allow(
    clippy::needless_pass_by_value,
    reason = "iced::event::listen_with gives the event by value"
)]
pub(super) fn released(
    event: Event,
    _status: event::Status,
    _window: window::Id,
) -> Option<Message> {
    match event {
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => Some(Message::Release),
        _ => None,
    }
}

impl App {
    fn offset_at(&self, position: Point) -> usize {
        let (row, column) = cell_at(position);
        let rope = self.current.buffer.document().rope();
        let line = self.top_line().saturating_add(row).min(rope.last_line());
        rope.offset_of_column(line, column)
            .or_else(|| rope.line_end(line))
            .unwrap_or(0)
    }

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
        let offset = self.offset_at(position);
        self.current.buffer.deactivate_mark();
        let _moved = self.current.buffer.goto(offset);
        self.drag = Some(self.current.buffer.point());
        self.follow_point();
    }

    pub(super) fn pointer_moved(&mut self, position: Point) {
        self.pointer = Some(position);
        let Some(anchor) = self.drag else {
            return;
        };
        if self.minibuffer.is_some() {
            return;
        }
        let offset = self.offset_at(position);
        let buffer = &mut self.current.buffer;
        if offset == buffer.point() {
            return;
        }
        if !buffer.active() || buffer.mark() != Some(anchor) {
            let _anchored = buffer.goto(anchor);
            buffer.set_mark();
        }
        let _moved = buffer.goto(offset);
        self.follow_point();
    }
}
