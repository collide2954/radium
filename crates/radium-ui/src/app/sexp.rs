use radium_mode::mode::Mode;
use radium_mode::r_code::r_code_span;
use radium_syntax::balance::{Stop, backward_expression, forward_expression};

use super::App;
use crate::strings::{Text, english};

#[cfg(test)]
mod tests;

pub const FORWARD_SEXP: &str = "forward-sexp";
pub const BACKWARD_SEXP: &str = "backward-sexp";
pub const MARK_SEXP: &str = "mark-sexp";
pub const KILL_SEXP: &str = "kill-sexp";

fn stop_text(stop: Stop) -> Text {
    match stop {
        Stop::Premature => Text::EndsPrematurely,
        Stop::Unbalanced => Text::Unbalanced,
    }
}

impl App {
    pub(super) fn move_over_expression(&mut self, forward: bool) {
        let text = self.text();
        let point = self.current.buffer.point();
        let Some((from, to)) = r_code_span(self.current.mode, &text, point) else {
            let _moved = if forward {
                self.current.buffer.forward_word()
            } else {
                self.current.buffer.backward_word()
            };
            return;
        };
        let code = text.get(from..to).unwrap_or("");
        let inside = point.saturating_sub(from);
        let found = if forward {
            forward_expression(code, inside)
        } else {
            backward_expression(code, inside)
        };
        match found {
            Ok(at) => {
                let _moved = self.current.buffer.goto(from + at);
            }
            Err(stop) => english(stop_text(stop)).clone_into(&mut self.echo),
        }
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
