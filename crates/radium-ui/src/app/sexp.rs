use radium_mode::r_code::r_code_span;
use radium_syntax::balance::{Stop, backward_expression, forward_expression};

use super::App;
use crate::strings::{Text, english};

#[cfg(test)]
mod tests;

pub const FORWARD_SEXP: &str = "forward-sexp";
pub const BACKWARD_SEXP: &str = "backward-sexp";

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
}
