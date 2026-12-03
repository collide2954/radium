use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};
use radium_mode::mode::Mode;

use super::App;
use crate::strings::{Text, english, fill};

#[cfg(test)]
mod tests;

pub const QUOTED_INSERT: &str = "quoted-insert";
const CONTROL_MASK: u32 = 0x1f;

fn control_char(letter: char) -> Option<char> {
    let upper = letter.to_ascii_uppercase();
    ('@'..='_')
        .contains(&upper)
        .then(|| char::from_u32(u32::from(upper) & CONTROL_MASK))
        .flatten()
}

fn quoted_char(key: Key) -> Option<char> {
    let modifiers = key.modifiers();
    match key.code() {
        KeyCode::Char(letter) if modifiers == Modifiers::NONE => Some(letter),
        KeyCode::Char(letter) if modifiers == Modifiers::CONTROL => control_char(letter),
        KeyCode::Named(named) if modifiers == Modifiers::NONE => match named {
            NamedKey::Space => Some(' '),
            NamedKey::Tab => Some('\t'),
            NamedKey::Return => Some('\r'),
            NamedKey::Backspace => Some('\u{7f}'),
            NamedKey::Escape => Some('\u{1b}'),
            _ => None,
        },
        _ => None,
    }
}

impl App {
    pub(super) fn open_quoted_insert(&mut self) {
        if self.current.mode == Mode::Directory {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        self.quoting = true;
        self.echo = fill(english(Text::Pending), &[("keys", "C-q")]);
    }

    pub(super) fn press_in_quoted(&mut self, key: Key) -> bool {
        if !self.quoting {
            return false;
        }
        self.quoting = false;
        self.echo.clear();
        match quoted_char(key) {
            Some(letter) => {
                let _inserted = self.current.buffer.insert(&letter.to_string());
            }
            None => english(Text::Quit).clone_into(&mut self.echo),
        }
        true
    }
}
