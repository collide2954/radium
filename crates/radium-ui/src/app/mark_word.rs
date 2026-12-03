use crate::strings::{Text, english};

use super::App;

pub(super) const MARK_WORD: &str = "mark-word";

impl App {
    pub(super) fn mark_word(&mut self) {
        let buffer = &mut self.current.buffer;
        let point = buffer.point();
        let extended = match buffer.mark() {
            Some(mark) if buffer.active() => Some(mark),
            _ => None,
        };
        let _start = buffer.goto(extended.unwrap_or(point));
        let _moved = if extended.is_some_and(|mark| mark < point) {
            buffer.backward_word()
        } else {
            buffer.forward_word()
        };
        buffer.set_mark();
        let _back = buffer.goto(point);
        if extended.is_none() {
            english(Text::MarkSet).clone_into(&mut self.echo);
        }
    }
}

#[cfg(test)]
mod tests;
