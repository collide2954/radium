use radium_mode::mode::Mode;
use radium_mode::r_code::r_code_span;
use radium_syntax::lexer::lex;
use radium_syntax::token::TokenKind;

use super::App;
use crate::strings::{Text, english};

#[cfg(test)]
mod tests;

pub const INSERT_ASSIGN: &str = "insert-assign";
const ASSIGN: &str = " <- ";
const MINUS: &str = "-";

fn in_string_or_comment(code: &str, at: usize) -> bool {
    let mut start = 0;
    for token in lex(code) {
        let end = start + token.length;
        let inside = match token.kind {
            TokenKind::String => start < at && at < end,
            TokenKind::Comment => start < at && at <= end,
            _ => false,
        };
        if inside {
            return true;
        }
        start = end;
    }
    false
}

fn is_blank(byte: u8) -> bool {
    byte == b' ' || byte == b'\t'
}

fn blanks_around(text: &str, at: usize) -> (usize, usize) {
    let bytes = text.as_bytes();
    let mut start = at;
    while start > 0 && bytes.get(start - 1).is_some_and(|byte| is_blank(*byte)) {
        start -= 1;
    }
    let mut end = at;
    while bytes.get(end).is_some_and(|byte| is_blank(*byte)) {
        end += 1;
    }
    (start, end)
}

impl App {
    fn in_r_code_body(&self, text: &str, point: usize) -> bool {
        r_code_span(self.current.mode, text, point).is_some_and(|(from, to)| {
            !in_string_or_comment(text.get(from..to).unwrap_or(""), point - from)
        })
    }

    pub(super) fn insert_assign(&mut self) {
        if self.current.mode == Mode::Directory {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        let text = self.text();
        let point = self.current.buffer.point();
        let (start, end, inserted) = if !self.in_r_code_body(&text, point) {
            (point, point, MINUS)
        } else if text
            .get(..point)
            .is_some_and(|before| before.ends_with(ASSIGN))
        {
            (point - ASSIGN.len(), point, MINUS)
        } else {
            let (start, end) = blanks_around(&text, point);
            (start, end, ASSIGN)
        };
        if self.current.buffer.change(start, end, inserted) {
            let _moved = self.current.buffer.goto(start + inserted.len());
        }
    }
}
