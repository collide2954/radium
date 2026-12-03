use radium_mode::mode::Mode;
use radium_mode::r_code::r_code_span;
use radium_syntax::lexer::lex;
use radium_syntax::token::TokenKind;

use super::{MARKER, is_blank};
use crate::app::App;
use crate::strings::{Text, english};

#[cfg(test)]
mod tests;

pub const COMMENT_DWIM: &str = "comment-dwim";
const COMMENT_COLUMN: usize = 32;

pub(super) fn aligned(code: &str, comment: &str) -> String {
    let width = code.chars().count();
    let padding = COMMENT_COLUMN
        .checked_sub(width)
        .filter(|gap| *gap > 0)
        .unwrap_or(1);
    format!("{code}{}{comment}", " ".repeat(padding))
}

fn marker_length(comment: &str) -> usize {
    let body = comment.trim_start_matches('#');
    comment.len() - body.trim_start_matches(' ').len()
}

fn comment_in_code(code: &str, from: usize, to: usize) -> Option<usize> {
    let mut start = 0;
    for token in lex(code) {
        if token.kind == TokenKind::Comment && start >= from && start < to {
            return Some(start);
        }
        start += token.length;
    }
    None
}

impl App {
    fn comment_on_line(&self, text: &str, start: usize, end: usize) -> Option<usize> {
        match r_code_span(self.current.mode, text, start) {
            Some((from, to)) => {
                let code = text.get(from..to)?;
                Some(from + comment_in_code(code, start - from, end - from)?)
            }
            None => Some(start + text.get(start..end)?.find('#')?),
        }
    }

    fn line_bounds(&self) -> (usize, usize) {
        let rope = self.current.buffer.document().rope();
        let line = rope.line_of(self.current.buffer.point()).unwrap_or(0);
        let start = rope.line_start(line).unwrap_or(0);
        (start, rope.line_end(line).unwrap_or(start))
    }

    fn indented(&self, text: &str, start: usize, body: &str) -> Option<String> {
        let target = self.indent_in(text, start)?;
        Some(format!("{}{body}", " ".repeat(target)))
    }

    fn dwim_line(&self, text: &str, start: usize, end: usize) -> Option<(String, usize)> {
        let line = text.get(start..end)?;
        if is_blank(line) {
            let changed = self
                .indented(text, start, MARKER)
                .unwrap_or_else(|| format!("{line}{MARKER}"));
            let point = changed.len();
            return Some((changed, point));
        }
        let found = self.comment_on_line(text, start, end);
        let comment = found.and_then(|at| text.get(at..end)).unwrap_or(MARKER);
        let code = line
            .get(..found.map_or(line.len(), |at| at - start))?
            .trim_end_matches([' ', '\t']);
        let changed = if is_blank(code) {
            self.indented(text, start, comment)
                .unwrap_or_else(|| line.to_owned())
        } else {
            aligned(code, comment)
        };
        let point = changed.len() - comment.len() + marker_length(comment);
        Some((changed, point))
    }

    pub(in crate::app) fn comment_dwim(&mut self) {
        if self.current.mode == Mode::Directory {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        if self.current.buffer.active() && self.current.buffer.mark().is_some() {
            self.comment_line();
            return;
        }
        let text = self.text();
        let (start, end) = self.line_bounds();
        let Some((changed, point)) = self.dwim_line(&text, start, end) else {
            return;
        };
        if self.current.buffer.change(start, end, &changed) {
            let _moved = self.current.buffer.goto(start + point);
        }
    }
}
