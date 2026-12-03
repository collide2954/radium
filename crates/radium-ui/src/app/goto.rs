use super::{App, Asking};
use crate::strings::{Text, english};

#[cfg(test)]
mod tests;

pub const GOTO_LINE: &str = "goto-line";
pub const GOTO_CHAR: &str = "goto-char";

fn index_of(input: &str) -> Option<usize> {
    let number: i64 = input.trim().parse().ok()?;
    let index = number.saturating_sub(1).max(0);
    Some(usize::try_from(index).unwrap_or(usize::MAX))
}

impl App {
    pub(super) fn open_goto_line(&mut self) {
        self.ask(Asking::Line, english(Text::GotoLine), Vec::new());
    }

    pub(super) fn open_goto_char(&mut self) {
        self.ask(Asking::Char, english(Text::GotoChar), Vec::new());
    }

    pub(super) fn goto_char(&mut self, input: &str) -> bool {
        let Some(index) = index_of(input) else {
            return false;
        };
        let text = self.text();
        let offset = text
            .char_indices()
            .nth(index)
            .map_or(text.len(), |(at, _)| at);
        let _moved = self.current.buffer.goto(offset);
        true
    }

    pub(super) fn goto_line(&mut self, input: &str) -> bool {
        let Some(line) = index_of(input) else {
            return false;
        };
        let buffer = &mut self.current.buffer;
        let rope = buffer.document().rope();
        let offset = rope.line_start(line).unwrap_or(rope.len());
        if !buffer.active() {
            buffer.set_mark();
            buffer.deactivate_mark();
            english(Text::MarkSet).clone_into(&mut self.echo);
        }
        let _moved = buffer.goto(offset);
        true
    }
}
