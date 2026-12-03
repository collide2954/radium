use radium_mode::mode::Mode;

use super::App;
use crate::strings::{Text, english};

#[cfg(test)]
mod tests;

pub const DELETE_TRAILING_WHITESPACE: &str = "delete-trailing-whitespace";

struct Edit {
    start: usize,
    end: usize,
    text: &'static str,
}

fn is_blank(byte: u8) -> bool {
    byte == b' ' || byte == b'\t'
}

fn line_ends(bytes: &[u8]) -> impl Iterator<Item = usize> + '_ {
    let feeds = bytes.iter().enumerate().filter(|(_, byte)| **byte == b'\n');
    feeds.map(|(at, _)| at).chain(std::iter::once(bytes.len()))
}

fn blank_runs(bytes: &[u8], start: usize, end: usize) -> Vec<Edit> {
    let mut edits = Vec::new();
    for eol in line_ends(bytes).filter(|&eol| eol > start && eol <= end) {
        let line = bytes.get(..eol).unwrap_or(&[]);
        let kept = line
            .iter()
            .rposition(|&byte| !is_blank(byte))
            .map_or(0, |at| at + 1);
        if kept < eol {
            edits.push(Edit {
                start: kept,
                end: eol,
                text: "",
            });
        }
    }
    edits
}

fn whole_buffer_edits(bytes: &[u8]) -> Vec<Edit> {
    let content_end = bytes
        .iter()
        .rposition(|&byte| !is_blank(byte) && byte != b'\n')
        .map_or(0, |at| at + 1);
    let mut edits = blank_runs(bytes, 0, content_end);
    let tail = bytes.get(content_end..).unwrap_or(&[]);
    let kept_tail = if tail.contains(&b'\n') { "\n" } else { "" };
    if tail != kept_tail.as_bytes() {
        edits.push(Edit {
            start: content_end,
            end: bytes.len(),
            text: kept_tail,
        });
    }
    edits
}

fn moved(point: usize, edits: &[Edit]) -> usize {
    let mut removed = 0;
    for edit in edits.iter().take_while(|edit| edit.start < point) {
        let inside = point.min(edit.end) - edit.start;
        removed += inside - inside.min(edit.text.len());
    }
    point.saturating_sub(removed)
}

impl App {
    pub(super) fn delete_trailing_whitespace(&mut self) {
        if self.current.mode == Mode::Directory {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        let text = self.text();
        let bytes = text.as_bytes();
        let buffer = &self.current.buffer;
        let point = buffer.point();
        let edits = match buffer.mark() {
            Some(mark) if buffer.active() => blank_runs(bytes, mark.min(point), mark.max(point)),
            _ => whole_buffer_edits(bytes),
        };
        let (Some(first), Some(last)) = (edits.first(), edits.last()) else {
            return;
        };
        let mut middle = String::new();
        let mut at = first.start;
        for edit in &edits {
            middle.push_str(text.get(at..edit.start).unwrap_or(""));
            middle.push_str(edit.text);
            at = edit.end;
        }
        let target = moved(point, &edits);
        if self.current.buffer.change(first.start, last.end, &middle) {
            let _moved = self.current.buffer.goto(target);
        }
    }
}
