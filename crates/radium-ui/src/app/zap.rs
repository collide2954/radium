use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};
use radium_mode::mode::Mode;
use radium_search::matching::insensitive;
use radium_search::search::find_forward;

use super::App;
use crate::strings::{Text, english, fill};

#[cfg(test)]
mod tests;

pub const ZAP_TO_CHAR: &str = "zap-to-char";

fn typed_char(key: Key) -> Option<char> {
    if key.modifiers() != Modifiers::NONE {
        return None;
    }
    match key.code() {
        KeyCode::Char(letter) => Some(letter),
        KeyCode::Named(NamedKey::Space) => Some(' '),
        KeyCode::Named(NamedKey::Return) => Some('\n'),
        KeyCode::Named(NamedKey::Tab) => Some('\t'),
        _ => None,
    }
}

impl App {
    pub(super) fn open_zap(&mut self) {
        if self.current.mode == Mode::Directory {
            self.dispatcher.forget();
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        self.zapping = true;
        english(Text::ZapToChar).clone_into(&mut self.echo);
    }

    pub(super) fn press_in_zap(&mut self, key: Key) -> bool {
        if !self.zapping {
            return false;
        }
        self.zapping = false;
        let Some(letter) = typed_char(key) else {
            self.dispatcher.forget();
            english(Text::Quit).clone_into(&mut self.echo);
            return true;
        };
        let needle = letter.to_string();
        let text = self.text();
        let point = self.current.buffer.point();
        let folded = insensitive(needle.as_bytes());
        let Some(at) = find_forward(text.as_bytes(), needle.as_bytes(), folded, point) else {
            self.dispatcher.forget();
            self.echo = fill(english(Text::SearchFailed), &[("string", &needle)]);
            return true;
        };
        let killed = self.current.buffer.kill_span(point, at + needle.len());
        let _kept = self.dispatcher.keep_window_kill(killed, &mut self.ring);
        self.echo.clear();
        true
    }
}
