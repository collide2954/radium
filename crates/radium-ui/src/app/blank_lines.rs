use radium_mode::mode::Mode;

use super::App;
use crate::strings::{Text, english};

#[cfg(test)]
mod tests;

pub const DELETE_BLANK_LINES: &str = "delete-blank-lines";

fn is_content(byte: u8) -> bool {
    !matches!(byte, b' ' | b'\t' | b'\n')
}

fn line_start(text: &str, at: usize) -> usize {
    text.get(..at)
        .and_then(|head| head.rfind('\n'))
        .map_or(0, |feed| feed + 1)
}

fn next_line(text: &str, at: usize) -> usize {
    text.get(at..)
        .and_then(|tail| tail.find('\n'))
        .map_or(text.len(), |feed| at + feed + 1)
}

fn blank_line(text: &str, start: usize) -> bool {
    let rest = text.get(start..).unwrap_or("");
    let line = rest.split('\n').next().unwrap_or("");
    line.bytes().all(|byte| !is_content(byte))
}

fn after_last_content(text: &str, before: usize) -> usize {
    let head = text.as_bytes().get(..before).unwrap_or(&[]);
    head.iter()
        .rposition(|&byte| is_content(byte))
        .map_or(0, |at| next_line(text, at))
}

fn first_content_line(text: &str, from: usize) -> usize {
    let tail = text.as_bytes().get(from..).unwrap_or(&[]);
    tail.iter()
        .position(|&byte| is_content(byte))
        .map_or(text.len(), |at| line_start(text, from + at))
}

struct Plan {
    start: usize,
    end: usize,
    kept: (usize, usize),
    point: usize,
}

fn plan(text: &str, point: usize) -> Plan {
    let bol = line_start(text, point);
    let after = next_line(text, bol);
    let has_next = text.get(bol..).is_some_and(|rest| rest.contains('\n'));
    let this_blank = blank_line(text, bol);
    let single = this_blank
        && !(has_next && blank_line(text, after))
        && (bol == 0 || !blank_line(text, line_start(text, bol - 1)));
    if single {
        let start = after_last_content(text, after);
        return Plan {
            start,
            end: after,
            kept: (after, after),
            point: start,
        };
    }
    let (start, kept_start) = if this_blank {
        (after_last_content(text, bol), bol)
    } else {
        (point, point)
    };
    Plan {
        start,
        end: first_content_line(text, after),
        kept: (kept_start, after),
        point: start,
    }
}

impl App {
    fn trim_blank_end(&mut self) {
        let text = self.text();
        let point = self.current.buffer.point();
        let rest = text.get(point..).unwrap_or("");
        let blank_end = rest
            .strip_suffix('\n')
            .is_some_and(|line| line.bytes().all(|byte| !is_content(byte)));
        if blank_end && point == line_start(&text, point) {
            let _deleted = self.current.buffer.change(point, text.len(), "");
        }
    }

    pub(super) fn delete_blank_lines(&mut self) {
        if self.current.mode == Mode::Directory {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        let text = self.text();
        let point = self.current.buffer.point();
        let plan = plan(&text, point);
        let kept = text.get(plan.kept.0..plan.kept.1).unwrap_or("");
        let middle = plan.kept.1.saturating_sub(plan.kept.0);
        if plan.end.saturating_sub(plan.start) != middle {
            let _changed = self.current.buffer.change(plan.start, plan.end, kept);
        }
        let _moved = self.current.buffer.goto(plan.point);
        self.trim_blank_end();
    }
}
