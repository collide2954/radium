use radium_indent::indent::{OFFSET, indentation};
use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};
use radium_mode::mode::Mode;
use radium_mode::r_code::r_code_span;

use super::App;
use crate::strings::{Text, english};

#[cfg(test)]
mod tests;

pub const INDENT: &str = "indent-for-tab-command";

fn is_blank(byte: Option<&u8>) -> bool {
    byte.is_some_and(|byte| *byte == b' ' || *byte == b'\t')
}

fn blank_end(text: &str, start: usize) -> usize {
    let bytes = text.as_bytes();
    let mut end = start;
    while is_blank(bytes.get(end)) {
        end += 1;
    }
    end
}

fn piece(text: &str, start: usize, end: usize) -> &str {
    text.get(start..end).unwrap_or("")
}

impl App {
    pub(super) fn indent_in(&self, text: &str, start: usize) -> Option<usize> {
        let (from, to) = r_code_span(self.current.mode, text, start)?;
        indentation(piece(text, from, to), start.checked_sub(from)?)
    }

    pub(super) fn in_r(&self) -> bool {
        r_code_span(self.current.mode, &self.text(), self.current.buffer.point()).is_some()
    }

    fn reindent(&mut self, line: usize) {
        let text = self.text();
        let Some(start) = self.current.buffer.document().rope().line_start(line) else {
            return;
        };
        let Some(target) = self.indent_in(&text, start) else {
            return;
        };
        let blank = blank_end(&text, start);
        let width = blank - start;
        let has_tab = text
            .as_bytes()
            .get(start..blank)
            .is_some_and(|blanks| blanks.contains(&b'\t'));
        let point = self.current.buffer.point();
        if width != target || has_tab {
            let _changed = self
                .current
                .buffer
                .change(start, blank, &" ".repeat(target));
        }
        let moved = if point <= blank {
            start + target
        } else {
            point - width + target
        };
        let _moved = self.current.buffer.goto(moved);
    }

    pub(super) fn indent_for_tab(&mut self) {
        if self.current.mode == Mode::Directory {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        if self.in_r() {
            self.reindent(self.point_line());
            return;
        }
        let buffer = &mut self.current.buffer;
        let column = buffer
            .document()
            .rope()
            .column_of(buffer.point())
            .unwrap_or(0);
        let _inserted = buffer.insert(&" ".repeat(OFFSET - column % OFFSET));
    }

    pub(super) fn press_electric(&mut self, key: Key) -> bool {
        if self.dispatcher.waiting() || key.modifiers() != Modifiers::NONE || !self.in_r() {
            return false;
        }
        let done = match key.code() {
            KeyCode::Named(NamedKey::Return) => self.electric_newline(),
            KeyCode::Char('}') => self.electric_brace(),
            _ => false,
        };
        if done {
            self.dispatcher.forget();
            self.echo.clear();
        }
        done
    }

    fn line_start(&self) -> Option<usize> {
        let rope = self.current.buffer.document().rope();
        rope.line_start(self.point_line())
    }

    fn replace_before_point(&mut self, start: usize, end: usize, replacement: &str) -> bool {
        let buffer = &mut self.current.buffer;
        if !buffer.change(start, end, replacement) {
            return false;
        }
        let _moved = buffer.goto(start + replacement.len());
        true
    }

    fn electric_newline(&mut self) -> bool {
        let text = self.text();
        let point = self.current.buffer.point();
        let Some(start) = self.line_start() else {
            return false;
        };
        let blank = blank_end(&text, start).min(point);
        let kept = piece(&text, blank, point).trim_end_matches([' ', '\t']);
        let prefix = match self.indent_in(&text, start) {
            Some(target) => format!("{}{kept}", " ".repeat(target)),
            None => piece(&text, start, point).to_owned(),
        };
        let rest = blank_end(&text, point);
        let after = format!(
            "{}{prefix}\n{}",
            piece(&text, 0, start),
            piece(&text, rest, text.len())
        );
        let new_start = start + prefix.len() + 1;
        let indent = self.indent_in(&after, new_start).unwrap_or(0);
        let replacement = format!("{prefix}\n{}", " ".repeat(indent));
        self.replace_before_point(start, rest, &replacement)
    }

    fn electric_brace(&mut self) -> bool {
        let text = self.text();
        let point = self.current.buffer.point();
        let Some(start) = self.line_start() else {
            return false;
        };
        let blank = blank_end(&text, start);
        if point < blank {
            return false;
        }
        let after = format!(
            "{}}}{}",
            piece(&text, 0, point),
            piece(&text, point, text.len())
        );
        let Some(target) = self.indent_in(&after, start) else {
            return false;
        };
        let replacement = format!("{}{}}}", " ".repeat(target), piece(&text, blank, point));
        self.replace_before_point(start, point, &replacement)
    }
}
