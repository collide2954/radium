use radium_mode::mode::Mode;
use radium_mode::r_code::r_code_span;
use radium_syntax::balance::{
    Stop, backward_expression, enclosing_group_start, forward_expression, next_group_inside,
};

use super::App;
use crate::strings::{Text, english};

#[cfg(test)]
mod tests;

pub const FORWARD_SEXP: &str = "forward-sexp";
pub const BACKWARD_SEXP: &str = "backward-sexp";
pub const MARK_SEXP: &str = "mark-sexp";
pub const KILL_SEXP: &str = "kill-sexp";
pub const BACKWARD_UP_LIST: &str = "backward-up-list";
pub const DOWN_LIST: &str = "down-list";

fn stop_text(stop: Stop) -> Text {
    match stop {
        Stop::Premature => Text::EndsPrematurely,
        Stop::Unbalanced => Text::Unbalanced,
    }
}

#[derive(Clone, Copy)]
pub(super) enum Motion {
    Forward,
    Backward,
    Up,
    Down,
}

fn scan(motion: Motion, code: &str, at: usize) -> Result<usize, Stop> {
    match motion {
        Motion::Forward => forward_expression(code, at),
        Motion::Backward => backward_expression(code, at),
        Motion::Up => enclosing_group_start(code, at),
        Motion::Down => next_group_inside(code, at),
    }
}

impl App {
    fn move_in_r_code(&mut self, motion: Motion) -> bool {
        let text = self.text();
        let point = self.current.buffer.point();
        let Some((from, to)) = r_code_span(self.current.mode, &text, point) else {
            return false;
        };
        let code = text.get(from..to).unwrap_or("");
        match scan(motion, code, point.saturating_sub(from)) {
            Ok(at) => {
                let _moved = self.current.buffer.goto(from + at);
            }
            Err(stop) => english(stop_text(stop)).clone_into(&mut self.echo),
        }
        true
    }

    pub(super) fn move_over_expression(&mut self, forward: bool) {
        let motion = if forward {
            Motion::Forward
        } else {
            Motion::Backward
        };
        if !self.move_in_r_code(motion) {
            let _moved = if forward {
                self.current.buffer.forward_word()
            } else {
                self.current.buffer.backward_word()
            };
        }
    }

    pub(super) fn move_by_group(&mut self, motion: Motion) {
        let _in_r_code = self.move_in_r_code(motion);
    }

    pub(super) fn mark_expression(&mut self) {
        let buffer = &self.current.buffer;
        let point = buffer.point();
        let start = match buffer.mark() {
            Some(mark) if buffer.active() => mark,
            _ => point,
        };
        let _at_start = self.current.buffer.goto(start);
        self.move_over_expression(true);
        if self.current.buffer.point() != start {
            self.current.buffer.set_mark();
        }
        let _back = self.current.buffer.goto(point);
    }

    pub(super) fn kill_expression(&mut self) {
        if self.current.mode == Mode::Directory {
            self.dispatcher.forget();
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        let point = self.current.buffer.point();
        self.move_over_expression(true);
        let end = self.current.buffer.point();
        let _back = self.current.buffer.goto(point);
        let killed = self.current.buffer.kill_span(point, end);
        let _kept = self.dispatcher.keep_window_kill(killed, &mut self.ring);
    }
}
