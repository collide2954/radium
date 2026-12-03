use radium_mode::mode::Mode;
use radium_mode::r_code::r_code_span;

use super::App;
use crate::strings::{Text, english};

#[cfg(test)]
mod tests;

pub const FILL_PARAGRAPH: &str = "fill-paragraph";
const FILL_COLUMN: usize = 70;

struct Line {
    start: usize,
    end: usize,
    lead: String,
    body: usize,
}

fn line_at(text: &str, start: usize, comment: bool) -> Option<Line> {
    let end = text
        .get(start..)
        .and_then(|rest| rest.find('\n'))
        .map_or(text.len(), |feed| start + feed);
    let line = text.get(start..end)?;
    let indent = line.len() - line.trim_start_matches([' ', '\t']).len();
    let after_indent = line.get(indent..)?;
    let marker = if comment {
        let hashes = after_indent.len() - after_indent.trim_start_matches('#').len();
        if hashes == 0 {
            return None;
        }
        hashes + usize::from(after_indent.get(hashes..)?.starts_with('\''))
    } else if after_indent.starts_with('#') || after_indent.starts_with("```") {
        return None;
    } else {
        0
    };
    let lead = line.get(..indent + marker)?.to_owned();
    let rest = line.get(indent + marker..)?;
    let body = start + indent + marker + rest.len() - rest.trim_start().len();
    (body < end).then_some(Line {
        start,
        end,
        lead,
        body,
    })
}

fn words(body: &str) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    let mut start = None;
    let ends = body
        .char_indices()
        .chain(std::iter::once((body.len(), ' ')));
    for (at, letter) in ends {
        match (letter.is_whitespace(), start) {
            (true, Some(begin)) => {
                found.push((begin, body.get(begin..at).unwrap_or("")));
                start = None;
            }
            (false, None) => start = Some(at),
            _ => {}
        }
    }
    found
}

fn starts_field(text: &str, line: &Line) -> bool {
    line.lead.ends_with("#'")
        && text
            .get(line.body..)
            .is_some_and(|body| body.starts_with('@'))
}

fn joins(text: &str, first: &Line, other: &Line, comment: bool) -> bool {
    !starts_field(text, other) && (!comment || first.lead == other.lead)
}

fn paragraph(text: &str, point: usize, comment: bool) -> Option<Vec<Line>> {
    let start = text.get(..point)?.rfind('\n').map_or(0, |feed| feed + 1);
    let current = line_at(text, start, comment)?;
    let mut lines = vec![current];
    while let Some(top) = lines
        .first()
        .filter(|top| top.start > 0 && !starts_field(text, top))
    {
        let above = text
            .get(..top.start - 1)?
            .rfind('\n')
            .map_or(0, |feed| feed + 1);
        match line_at(text, above, comment) {
            Some(line) if !comment || line.lead == top.lead => lines.insert(0, line),
            _ => break,
        }
    }
    while let Some(bottom) = lines.last().filter(|bottom| bottom.end < text.len()) {
        match line_at(text, bottom.end + 1, comment) {
            Some(line) if joins(text, &lines[0], &line, comment) => lines.push(line),
            _ => break,
        }
    }
    Some(lines)
}

fn filled(text: &str, lines: &[Line], point: usize, comment: bool) -> (String, usize) {
    let lead = lines
        .first()
        .map_or(String::new(), |line| line.lead.clone());
    let prefix = if comment { format!("{lead} ") } else { lead };
    let mut out = String::new();
    let mut width = 0;
    let mut target = None;
    for line in lines {
        let body = text.get(line.body..line.end).unwrap_or("");
        for (at, word) in words(body) {
            let words = word.chars().count();
            if width == 0 || width + 1 + words > FILL_COLUMN {
                if width > 0 {
                    out.push('\n');
                }
                out.push_str(&prefix);
                width = prefix.chars().count();
            } else {
                out.push(' ');
                width += 1;
            }
            let word_start = line.body + at;
            if target.is_none() && point < word_start + word.len() {
                target = Some(out.len() + point.saturating_sub(word_start));
            }
            out.push_str(word);
            width += words;
        }
    }
    let point_in = target.unwrap_or(out.len());
    (out, point_in)
}

impl App {
    pub(super) fn fill_paragraph(&mut self) {
        let mode = self.current.mode;
        if self.current.read_only {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        let text = self.text();
        let point = self.current.buffer.point();
        let comment = r_code_span(mode, &text, point).is_some();
        if !comment && mode != Mode::Text && mode != Mode::Markdown {
            return;
        }
        let Some(lines) = paragraph(&text, point, comment) else {
            return;
        };
        let (Some(first), Some(last)) = (lines.first(), lines.last()) else {
            return;
        };
        let (start, end) = (first.start, last.end);
        let (out, offset) = filled(&text, &lines, point, comment);
        if text.get(start..end) != Some(out.as_str()) {
            let _changed = self.current.buffer.change(start, end, &out);
        }
        let _moved = self.current.buffer.goto(start + offset);
    }
}
