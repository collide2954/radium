use super::App;
use crate::strings::{Text, english, fill};

#[cfg(test)]
mod tests;

pub const WHAT_CURSOR_POSITION: &str = "what-cursor-position";
pub const WHAT_LINE: &str = "what-line";
const CONTROL_OFFSET: u32 = 0x60;

fn key_name(letter: char) -> String {
    match letter {
        ' ' => "SPC".to_owned(),
        '\t' => "TAB".to_owned(),
        '\r' => "RET".to_owned(),
        '\u{1b}' => "ESC".to_owned(),
        '\u{7f}' => "DEL".to_owned(),
        '\0' => "C-@".to_owned(),
        control if control < ' ' => {
            let base = char::from_u32(u32::from(control) + CONTROL_OFFSET).unwrap_or(control);
            format!("C-{base}")
        }
        other => other.to_string(),
    }
}

fn percent(before: usize, total: usize) -> usize {
    let divisor = total.max(1);
    let scaled = before * 100;
    let quotient = scaled / divisor;
    let twice_rest = (scaled % divisor) * 2;
    let up = twice_rest > divisor || (twice_rest == divisor && quotient % 2 == 1);
    quotient + usize::from(up)
}

impl App {
    pub(super) fn what_line(&mut self) {
        let rope = self.current.buffer.document().rope();
        let line = rope
            .line_of(self.current.buffer.point())
            .unwrap_or(0)
            .saturating_add(1);
        self.echo = fill(english(Text::WhatLine), &[("line", &line.to_string())]);
    }

    pub(super) fn what_cursor_position(&mut self) {
        let text = self.text();
        let point = self.current.buffer.point();
        let rope = self.current.buffer.document().rope();
        let column = rope.column_of(point).unwrap_or(0).to_string();
        let before = text.get(..point).unwrap_or("").chars().count();
        let total = text.chars().count();
        let position = (before + 1).to_string();
        let total_text = total.to_string();
        let Some(letter) = text.get(point..).and_then(|rest| rest.chars().next()) else {
            self.echo = fill(
                english(Text::EndPosition),
                &[
                    ("point", &position),
                    ("total", &total_text),
                    ("column", &column),
                ],
            );
            return;
        };
        let code = u32::from(letter);
        let file = if letter.is_ascii() {
            ""
        } else {
            english(Text::FileBytes)
        };
        self.echo = fill(
            english(Text::CharPosition),
            &[
                ("char", &key_name(letter)),
                ("code", &code.to_string()),
                ("octal", &format!("{code:o}")),
                ("hex", &format!("{code:x}")),
                ("file", file),
                ("point", &position),
                ("total", &total_text),
                ("percent", &percent(before, total).to_string()),
                ("column", &column),
            ],
        );
    }
}
