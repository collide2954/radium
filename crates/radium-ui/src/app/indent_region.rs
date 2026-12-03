use radium_mode::mode::Mode;

use super::App;
use crate::strings::{Text, english};

#[cfg(test)]
mod tests;

pub const INDENT_REGION: &str = "indent-region";

fn blank_end(text: &str, start: usize) -> usize {
    let rest = text.get(start..).unwrap_or("");
    start + rest.len() - rest.trim_start_matches([' ', '\t']).len()
}

fn shifted(offset: usize, start: usize, blank: usize, target: usize) -> usize {
    if offset >= blank {
        offset - (blank - start) + target
    } else if offset > start {
        start + target
    } else {
        offset
    }
}

impl App {
    fn line_range(&self, start: usize, end: usize) -> Option<(usize, usize)> {
        let rope = self.current.buffer.document().rope();
        let first = rope.line_of(start)?;
        let last = rope.line_of(end)?;
        let ends_at_line_start = end > start && rope.line_start(last) == Some(end);
        Some((first, if ends_at_line_start { last - 1 } else { last }))
    }

    fn indent_line_keeping(&mut self, line: usize, kept: &mut [usize; 2]) {
        let text = self.text();
        let Some(start) = self.current.buffer.document().rope().line_start(line) else {
            return;
        };
        let Some(target) = self.indent_in(&text, start) else {
            return;
        };
        let blank = blank_end(&text, start);
        if text.get(start..blank) == Some(" ".repeat(target).as_str()) {
            return;
        }
        if self
            .current
            .buffer
            .change(start, blank, &" ".repeat(target))
        {
            for offset in kept.iter_mut() {
                *offset = shifted(*offset, start, blank, target);
            }
        }
    }

    pub(super) fn indent_region(&mut self) {
        if self.current.mode == Mode::Directory {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        let point = self.current.buffer.point();
        let Some(mark) = self.current.buffer.mark() else {
            english(Text::NoMark).clone_into(&mut self.echo);
            return;
        };
        let Some((first, last)) = self.line_range(point.min(mark), point.max(mark)) else {
            return;
        };
        let mut kept = [point, mark];
        for line in first..=last {
            self.indent_line_keeping(line, &mut kept);
        }
        let buffer = &mut self.current.buffer;
        let _at_mark = buffer.goto(kept[1]);
        buffer.set_mark();
        buffer.deactivate_mark();
        let _at_point = buffer.goto(kept[0]);
    }
}
