use radium_command::command::Command;
use radium_indent::indent::{OFFSET, indentation};
use radium_mode::mode::Mode;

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

fn trailing_start(text: &str, start: usize, end: usize) -> usize {
    let bytes = text.as_bytes();
    let mut at = end;
    while at > start && is_blank(bytes.get(at - 1)) {
        at -= 1;
    }
    at
}

impl App {
    fn reindent(&mut self, line: usize) {
        let text = self.text();
        let Some(start) = self.current.buffer.document().rope().line_start(line) else {
            return;
        };
        let Some(target) = indentation(&text, start) else {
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

    fn trim(&mut self, line: usize) {
        let text = self.text();
        let rope = self.current.buffer.document().rope();
        let (Some(start), Some(end)) = (rope.line_start(line), rope.line_end(line)) else {
            return;
        };
        let from = trailing_start(&text, start, end);
        let point = self.current.buffer.point();
        if from < end && self.current.buffer.change(from, end, "") {
            let _moved = self.current.buffer.goto(point - (end - from));
        }
    }

    pub(super) fn indent_for_tab(&mut self) {
        if self.current.mode == Mode::Directory {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        if self.current.mode == Mode::R {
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

    pub(super) fn electric(&mut self, command: Command) {
        if self.current.mode != Mode::R {
            return;
        }
        let line = self.point_line();
        match command {
            Command::Newline => {
                let previous = line.saturating_sub(1);
                self.reindent(previous);
                self.trim(previous);
                self.reindent(line);
            }
            Command::SelfInsert('}') => self.reindent(line),
            _ => {}
        }
    }
}
