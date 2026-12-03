use radium_mode::mode::Mode;

use super::App;
use crate::strings::{Text, english};

#[cfg(test)]
mod tests;

pub const SORT_LINES: &str = "sort-lines";
pub const REVERSE_REGION: &str = "reverse-region";

fn reordered(region: &str, sort: bool) -> String {
    let body = region.strip_suffix('\n');
    let mut lines: Vec<&str> = body.unwrap_or(region).split('\n').collect();
    if sort {
        lines.sort_unstable();
    } else {
        lines.reverse();
    }
    let mut out = lines.join("\n");
    if body.is_some() {
        out.push('\n');
    }
    out
}

impl App {
    fn reorder_lines(&mut self, sort: bool) {
        if self.current.mode == Mode::Directory {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        let point = self.current.buffer.point();
        let Some(mark) = self.current.buffer.mark() else {
            english(Text::NoMark).clone_into(&mut self.echo);
            return;
        };
        let (start, end) = (point.min(mark), point.max(mark));
        let text = self.text();
        let region = text.get(start..end).unwrap_or("");
        let changed = reordered(region, sort);
        if changed != region && self.current.buffer.change(start, end, &changed) {
            let _moved = self.current.buffer.goto(point);
        }
    }

    pub(super) fn sort_lines(&mut self) {
        self.reorder_lines(true);
    }

    pub(super) fn reverse_region(&mut self) {
        self.reorder_lines(false);
    }
}
