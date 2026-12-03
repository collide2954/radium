use super::App;
use crate::strings::{Text, english};

pub(super) const UNTABIFY: &str = "untabify";
const TAB_WIDTH: usize = 8;

fn untabified(
    text: &str,
    line_start: usize,
    start: usize,
    end: usize,
) -> (String, Vec<(usize, usize)>) {
    let mut column = 0;
    let mut out = String::new();
    let mut added = Vec::new();
    for (at, letter) in text.get(line_start..end).unwrap_or("").char_indices() {
        let at = line_start + at;
        let width = match letter {
            '\n' => {
                column = 0;
                0
            }
            '\t' => TAB_WIDTH - column % TAB_WIDTH,
            _ => 1,
        };
        column += width;
        if at < start {
            continue;
        }
        if letter == '\t' {
            out.push_str(&" ".repeat(width));
            added.push((at, width - 1));
        } else {
            out.push(letter);
        }
    }
    (out, added)
}

impl App {
    pub(super) fn untabify(&mut self) {
        if self.current.read_only {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        let buffer = &self.current.buffer;
        let point = buffer.point();
        let Some(mark) = buffer.mark() else {
            english(Text::NoMark).clone_into(&mut self.echo);
            return;
        };
        let (start, end) = (point.min(mark), point.max(mark));
        let rope = buffer.document().rope();
        let line_start = rope
            .line_of(start)
            .and_then(|line| rope.line_start(line))
            .unwrap_or(0);
        let text = self.text();
        let (changed, added) = untabified(&text, line_start, start, end);
        if added.is_empty() || !self.current.buffer.change(start, end, &changed) {
            return;
        }
        let shift: usize = added
            .iter()
            .filter(|(at, _)| *at < point)
            .map(|(_, more)| more)
            .sum();
        let _moved = self.current.buffer.goto(point + shift);
    }
}

#[cfg(test)]
mod tests;
