use radium_mode::mode::Mode;

use super::App;
use crate::strings::{Text, english};

mod dwim;

#[cfg(test)]
mod tests;

pub const COMMENT_LINE: &str = "comment-line";
pub use dwim::COMMENT_DWIM;
const MARKER: &str = "# ";

fn indentation(line: &str) -> usize {
    line.len() - line.trim_start_matches([' ', '\t']).len()
}

fn is_blank(line: &str) -> bool {
    line.trim_matches([' ', '\t']).is_empty()
}

fn is_comment(line: &str) -> bool {
    line.trim_start_matches([' ', '\t']).starts_with('#')
}

fn uncommented(line: &str) -> String {
    let width = indentation(line);
    let (blanks, rest) = line.split_at(width);
    let body = rest.strip_prefix('#').unwrap_or(rest);
    let body = body.strip_prefix(' ').unwrap_or(body);
    format!("{blanks}{body}")
}

pub(super) fn toggle(lines: &str) -> String {
    let filled: Vec<&str> = lines.split('\n').filter(|line| !is_blank(line)).collect();
    let uncomment = !filled.is_empty() && filled.iter().all(|line| is_comment(line));
    let column = filled
        .iter()
        .map(|line| indentation(line))
        .min()
        .unwrap_or(0);
    let changed: Vec<String> = lines
        .split('\n')
        .map(|line| {
            if is_blank(line) {
                line.to_owned()
            } else if uncomment {
                uncommented(line)
            } else {
                let (blanks, rest) = line.split_at(column);
                format!("{blanks}{MARKER}{rest}")
            }
        })
        .collect();
    changed.join("\n")
}

impl App {
    pub(super) fn comment_line(&mut self) {
        if self.current.mode == Mode::Directory {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        let text = self.text();
        let buffer = &self.current.buffer;
        let rope = buffer.document().rope();
        let point = buffer.point();
        let region = buffer.region().filter(|_| buffer.active());
        let (from, to) = region.map_or((point, point), |span| (span.start(), span.end()));
        let first = rope.line_of(from).unwrap_or(0);
        let last = rope.line_of(to).unwrap_or(first);
        let start = rope.line_start(first).unwrap_or(0);
        let end = rope.line_end(last).unwrap_or(text.len());
        let next = (last + 1).min(rope.last_line());
        let Some(lines) = text.get(start..end) else {
            return;
        };
        let changed = toggle(lines);
        let after_point = region.is_some() && point >= to;
        let buffer = &mut self.current.buffer;
        if !buffer.change(start, end, &changed) {
            return;
        }
        let rope = buffer.document().rope();
        let target = if region.is_some() {
            if after_point {
                start + changed.len()
            } else {
                start
            }
        } else {
            let line_start = rope.line_start(next).unwrap_or(0);
            let line_end = rope.line_end(next).unwrap_or(line_start);
            let line = self.text();
            line_start + indentation(line.get(line_start..line_end).unwrap_or(""))
        };
        let _moved = self.current.buffer.goto(target);
    }
}
