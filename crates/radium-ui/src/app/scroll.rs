use std::cmp::Ordering;

use iced::mouse::ScrollDelta;

use radium_window::window::Place;

use super::App;
use crate::strings::{Text, english};
use crate::tokens::{
    CODE_SIZE, INTERFACE_SIZE, LINE_FACTOR, SPACE_MEDIUM, SPACE_SMALL, TITLE_BAR_HEIGHT,
};

#[cfg(test)]
mod tests;

pub const SCROLL_UP: &str = "scroll-up-command";
pub const SCROLL_DOWN: &str = "scroll-down-command";
pub const RECENTER: &str = "recenter-top-bottom";
pub const DEFAULT_ROWS: usize = 40;
const WHEEL_LINES: f32 = 3.0;

#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the counts are small and the row count is not negative after the check"
)]
pub(super) fn visible_rows(height: Option<f32>, candidates: usize) -> usize {
    let Some(height) = height else {
        return DEFAULT_ROWS;
    };
    let interface_line = INTERFACE_SIZE * LINE_FACTOR;
    let bars = 2.0 * (interface_line + 2.0 * SPACE_SMALL);
    let chrome = TITLE_BAR_HEIGHT + 2.0 * SPACE_MEDIUM + bars + candidates as f32 * interface_line;
    let rows = ((height - chrome) / (CODE_SIZE * LINE_FACTOR)).floor();
    if rows < 1.0 { 1 } else { rows as usize }
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the line count is rounded and not negative"
)]
pub(super) fn wheel_lines(delta: ScrollDelta) -> (bool, usize) {
    let lines = match delta {
        ScrollDelta::Lines { y, .. } => y * WHEEL_LINES,
        ScrollDelta::Pixels { y, .. } => y / (CODE_SIZE * LINE_FACTOR),
    };
    (lines < 0.0, lines.abs().round() as usize)
}

impl App {
    pub(super) fn wheel(&mut self, delta: ScrollDelta) {
        let (forward, amount) = wheel_lines(delta);
        if forward {
            let count = self.line_count();
            self.current.window.scroll_lines_forward(amount, count);
        } else {
            self.current.window.scroll_lines_backward(amount);
        }
        self.keep_point_inside();
    }

    pub(super) fn point_line(&self) -> usize {
        let buffer = &self.current.buffer;
        buffer
            .document()
            .rope()
            .line_of(buffer.point())
            .unwrap_or(0)
    }

    fn line_count(&self) -> usize {
        let rope = self.current.buffer.document().rope();
        rope.line_of(rope.len()).unwrap_or(0).saturating_add(1)
    }

    pub(super) fn follow_point(&mut self) {
        let rows = visible_rows(self.height, self.shown_candidates().len());
        let line = self.point_line();
        self.current.window.resize(rows);
        self.current.window.follow(line);
    }

    fn keep_point_inside(&mut self) {
        let line = self.point_line();
        let target = self.current.window.nearest(line);
        let buffer = &mut self.current.buffer;
        match line.cmp(&target) {
            Ordering::Less => (line..target).for_each(|_| {
                buffer.next_line();
            }),
            Ordering::Greater => (target..line).for_each(|_| {
                buffer.previous_line();
            }),
            Ordering::Equal => {}
        }
    }

    pub(super) fn scroll(&mut self, name: &str) {
        self.echo.clear();
        let moved = match name {
            SCROLL_UP => {
                let count = self.line_count();
                self.current.window.scroll_forward(count)
            }
            SCROLL_DOWN => self.current.window.scroll_backward(),
            _ => {
                let line = self.point_line();
                let place = self.previous_place.map_or(Place::Middle, Place::next);
                self.current.window.place(line, place);
                self.place = Some(place);
                true
            }
        };
        if moved {
            self.keep_point_inside();
        } else if name == SCROLL_UP {
            english(Text::EndOfBuffer).clone_into(&mut self.echo);
        } else {
            english(Text::BeginningOfBuffer).clone_into(&mut self.echo);
        }
    }

    #[must_use]
    pub fn top_line(&self) -> usize {
        self.current.window.top()
    }

    #[must_use]
    pub fn rows(&self) -> usize {
        self.current.window.rows()
    }
}
