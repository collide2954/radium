use std::collections::HashSet;

use super::App;
use crate::strings::{Text, english, fill};

pub(super) const DELETE_DUPLICATE_LINES: &str = "delete-duplicate-lines";

struct Removal {
    from: usize,
    to: usize,
    kept: String,
    removed: Vec<(usize, usize)>,
}

fn line_start(text: &str, at: usize) -> usize {
    text.get(..at)
        .and_then(|before| before.rfind('\n'))
        .map_or(0, |feed| feed + 1)
}

fn removal(text: &str, start: usize, end: usize) -> Removal {
    let from = line_start(text, start);
    let mut seen = HashSet::new();
    let mut kept = String::new();
    let mut removed = Vec::new();
    let mut at = from;
    while at < end && at < text.len() {
        let rest = text.get(at..).unwrap_or("");
        let length = rest.find('\n').map_or(rest.len(), |feed| feed + 1);
        let whole = rest.get(..length).unwrap_or("");
        if seen.insert(whole.trim_end_matches('\n')) {
            kept.push_str(whole);
        } else {
            removed.push((at, at + length));
        }
        at += length;
    }
    Removal {
        from,
        to: at,
        kept,
        removed,
    }
}

fn moved(point: usize, removed: &[(usize, usize)]) -> usize {
    let mut gone = 0;
    for &(start, end) in removed {
        if end <= point {
            gone += end - start;
        } else if start < point {
            return start - gone;
        }
    }
    point - gone
}

impl App {
    pub(super) fn delete_duplicate_lines(&mut self) {
        if self.current.read_only {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        let point = self.current.buffer.point();
        let Some(mark) = self.current.buffer.mark() else {
            english(Text::NoMark).clone_into(&mut self.echo);
            return;
        };
        let text = self.text();
        let plan = removal(&text, point.min(mark), point.max(mark));
        let count = plan.removed.len();
        if count > 0 && self.current.buffer.change(plan.from, plan.to, &plan.kept) {
            let _moved = self.current.buffer.goto(moved(point, &plan.removed));
        }
        let pattern = if count == 1 {
            Text::DeletedDuplicateLine
        } else {
            Text::DeletedDuplicateLines
        };
        self.echo = fill(english(pattern), &[("count", &count.to_string())]);
    }
}

#[cfg(test)]
mod tests;
