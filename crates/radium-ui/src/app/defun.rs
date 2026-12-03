use radium_mode::r_code::r_code_span;
use radium_syntax::top_level::top_level_spans;

use super::App;

#[cfg(test)]
mod tests;

pub const BEGINNING_OF_DEFUN: &str = "beginning-of-defun";
pub const END_OF_DEFUN: &str = "end-of-defun";

fn after_end(code: &str, end: usize) -> usize {
    let rest = code.get(end..).unwrap_or("");
    let after = end + rest.len() - rest.trim_start_matches([' ', '\t']).len();
    match code.as_bytes().get(after) {
        Some(b'\n') => after + 1,
        Some(b'#') => code
            .get(after..)
            .and_then(|tail| tail.find('\n'))
            .map_or(code.len(), |feed| after + feed + 1),
        _ => after,
    }
}

fn target(code: &str, at: usize, forward: bool) -> usize {
    let spans = top_level_spans(code);
    if forward {
        spans
            .iter()
            .map(|&(_, end)| end)
            .find(|&end| end > at)
            .map_or(code.len(), |end| after_end(code, end))
    } else {
        spans
            .iter()
            .rev()
            .map(|&(start, _)| start)
            .find(|&start| start < at)
            .unwrap_or(0)
    }
}

impl App {
    pub(super) fn move_over_defun(&mut self, forward: bool) {
        let text = self.text();
        let point = self.current.buffer.point();
        let Some((from, to)) = r_code_span(self.current.mode, &text, point) else {
            return;
        };
        let code = text.get(from..to).unwrap_or("");
        let at = target(code, point.saturating_sub(from), forward);
        let _moved = self.current.buffer.goto(from + at);
    }
}
