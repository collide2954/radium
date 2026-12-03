use radium_mode::mode::Mode;

use super::App;
use crate::strings::{Text, english};

#[cfg(test)]
mod tests;

pub const TRANSPOSE_LINES: &str = "transpose-lines";
pub const TRANSPOSE_WORDS: &str = "transpose-words";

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

    fn word_pair(&mut self) -> Option<(usize, usize, usize, usize)> {
        let buffer = &mut self.current.buffer;
        let _back = buffer.backward_word();
        let first_start = buffer.point();
        let _forward = buffer.forward_word();
        let first_end = buffer.point();
        let _next = buffer.forward_word();
        let second_end = buffer.point();
        let _start = buffer.backward_word();
        let second_start = buffer.point();
        (first_end <= second_start && first_start < first_end && second_start < second_end)
            .then_some((first_start, first_end, second_start, second_end))
    }

    pub(super) fn transpose_words(&mut self) {
        if self.current.mode == Mode::Directory {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        let point = self.current.buffer.point();
        let Some((first_start, first_end, second_start, second_end)) = self.word_pair() else {
            let _back = self.current.buffer.goto(point);
            english(Text::NothingToTranspose).clone_into(&mut self.echo);
            return;
        };
        let text = self.text();
        let piece = |start: usize, end: usize| text.get(start..end).unwrap_or("");
        let swapped = [
            piece(second_start, second_end),
            piece(first_end, second_start),
            piece(first_start, first_end),
        ]
        .concat();
        if self
            .current
            .buffer
            .change(first_start, second_end, &swapped)
        {
            let _moved = self.current.buffer.goto(second_end);
        }
    }
}
