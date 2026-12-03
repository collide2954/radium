use radium_mode::mode::Mode;

use super::App;
use crate::strings::{Text, english};

#[cfg(test)]
mod tests;

pub const TRANSPOSE_LINES: &str = "transpose-lines";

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

fn with_feed(line: &str) -> String {
    if line.ends_with('\n') {
        line.to_owned()
    } else {
        format!("{line}\n")
    }
}

fn swapped(text: &str, point: usize) -> (usize, usize, String) {
    let current = line_start(text, point);
    let first = if current == 0 {
        0
    } else {
        line_start(text, current - 1)
    };
    let middle = next_line(text, first);
    let end = next_line(text, middle);
    let upper = with_feed(text.get(first..middle).unwrap_or(""));
    let lower = with_feed(text.get(middle..end).unwrap_or(""));
    (first, end, lower + &upper)
}

impl App {
    pub(super) fn transpose_lines(&mut self) {
        if self.current.mode == Mode::Directory {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        let text = self.text();
        let (start, end, lines) = swapped(&text, self.current.buffer.point());
        if self.current.buffer.change(start, end, &lines) {
            let _moved = self.current.buffer.goto(start + lines.len());
        }
    }
}
