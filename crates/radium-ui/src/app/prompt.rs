use radium_command::command::COMMAND_NAMES;
use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};
use radium_minibuffer::minibuffer::Minibuffer;

use super::{App, echo_of};
use crate::strings::{Text, english, fill};

#[cfg(test)]
mod tests;

pub const EXTENDED_COMMAND: &str = "execute-extended-command";
const SHOWN: usize = 10;

enum Action {
    Insert(char),
    DeleteBackward,
    Next,
    Previous,
    Accept,
    Quit,
    Ignore,
}

fn action_of(key: Key) -> Action {
    let modifiers = key.modifiers();
    let plain = modifiers == Modifiers::NONE;
    match key.code() {
        KeyCode::Char(letter) if plain => Action::Insert(letter),
        KeyCode::Named(NamedKey::Space) if plain => Action::Insert(' '),
        KeyCode::Named(NamedKey::Backspace) => Action::DeleteBackward,
        KeyCode::Named(NamedKey::Down) => Action::Next,
        KeyCode::Named(NamedKey::Up) => Action::Previous,
        KeyCode::Named(NamedKey::Return) => Action::Accept,
        KeyCode::Named(NamedKey::Escape) => Action::Quit,
        KeyCode::Char('n') if modifiers == Modifiers::CONTROL => Action::Next,
        KeyCode::Char('p') if modifiers == Modifiers::CONTROL => Action::Previous,
        KeyCode::Char('g') if modifiers == Modifiers::CONTROL => Action::Quit,
        _ => Action::Ignore,
    }
}

impl App {
    pub(super) fn open_extended_command(&mut self) {
        let names = COMMAND_NAMES
            .iter()
            .map(|name| (*name).to_owned())
            .collect();
        self.minibuffer = Some(Minibuffer::new(english(Text::ExtendedCommand), names));
        self.echo.clear();
    }

    pub(super) fn press_in_minibuffer(&mut self, key: Key) {
        let Some(minibuffer) = self.minibuffer.as_mut() else {
            return;
        };
        match action_of(key) {
            Action::Insert(letter) => minibuffer.insert(letter),
            Action::DeleteBackward => {
                minibuffer.delete_backward();
            }
            Action::Next => {
                minibuffer.select_next();
            }
            Action::Previous => {
                minibuffer.select_previous();
            }
            Action::Accept => {
                if let Some(name) = minibuffer.choice().map(str::to_owned) {
                    self.minibuffer = None;
                    let outcome =
                        self.dispatcher
                            .run_named(&name, &mut self.buffer, &mut self.ring);
                    self.echo = echo_of(&outcome);
                }
            }
            Action::Quit => {
                self.minibuffer = None;
                english(Text::Quit).clone_into(&mut self.echo);
            }
            Action::Ignore => {}
        }
    }

    #[must_use]
    pub fn prompt_line(&self) -> Option<String> {
        let minibuffer = self.minibuffer.as_ref()?;
        let total = minibuffer.matches().len();
        let index = minibuffer.selected().map_or(0, |selected| selected + 1);
        let count = fill(
            english(Text::Count),
            &[("index", &index.to_string()), ("total", &total.to_string())],
        );
        Some(format!(
            "{count}{}{}",
            minibuffer.prompt(),
            minibuffer.input()
        ))
    }

    #[must_use]
    pub fn shown_candidates(&self) -> Vec<(String, bool)> {
        let Some(minibuffer) = self.minibuffer.as_ref() else {
            return Vec::new();
        };
        let selected = minibuffer.selected().unwrap_or(0);
        let start = (selected + 1).saturating_sub(SHOWN);
        minibuffer
            .matches()
            .iter()
            .enumerate()
            .skip(start)
            .take(SHOWN)
            .filter_map(|(place, index)| {
                let name = minibuffer.candidates().get(*index)?;
                Some((name.clone(), place == selected))
            })
            .collect()
    }
}
