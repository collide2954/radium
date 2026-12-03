use radium_mode::mode::Mode;

use super::App;
use crate::strings::{Text, english};

#[cfg(test)]
mod tests;

pub const UPCASE_WORD: &str = "upcase-word";
pub const DOWNCASE_WORD: &str = "downcase-word";
pub const CAPITALIZE_WORD: &str = "capitalize-word";

pub(in crate::app) fn is_word(letter: char) -> bool {
    letter.is_ascii_alphanumeric() || !letter.is_ascii()
}

pub(super) fn capitalized(text: &str) -> String {
    let mut previous = '\n';
    let mut out = String::with_capacity(text.len());
    for letter in text.chars() {
        if is_word(previous) {
            out.extend(letter.to_lowercase());
        } else {
            out.extend(letter.to_uppercase());
        }
        previous = letter;
    }
    out
}

impl App {
    pub(super) fn change_word_case(&mut self, name: &str) {
        if self.current.mode == Mode::Directory {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        let buffer = &mut self.current.buffer;
        let point = buffer.point();
        if !buffer.forward_word() {
            return;
        }
        let end = buffer.point();
        let _back = buffer.goto(point);
        let text = self.text();
        let piece = text.get(point..end).unwrap_or("");
        let changed = match name {
            UPCASE_WORD => piece.to_uppercase(),
            DOWNCASE_WORD => piece.to_lowercase(),
            _ => capitalized(piece),
        };
        if self.current.buffer.change(point, end, &changed) {
            let _moved = self.current.buffer.goto(point + changed.len());
        }
    }
}
