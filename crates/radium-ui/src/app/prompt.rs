use radium_command::command::COMMAND_NAMES;
use radium_command::dispatcher::Outcome;
use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};
use radium_minibuffer::minibuffer::Minibuffer;

use super::{APP_COMMANDS, App, Asking, Purpose, echo_of};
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
    AcceptInput,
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
        KeyCode::Named(NamedKey::Return) if modifiers == Modifiers::META => Action::AcceptInput,
        KeyCode::Named(NamedKey::Return) => Action::Accept,
        KeyCode::Named(NamedKey::Escape) => Action::Quit,
        KeyCode::Char('n') if modifiers == Modifiers::CONTROL => Action::Next,
        KeyCode::Char('p') if modifiers == Modifiers::CONTROL => Action::Previous,
        KeyCode::Char('g') if modifiers == Modifiers::CONTROL => Action::Quit,
        _ => Action::Ignore,
    }
}

impl App {
    pub(super) fn ask(&mut self, asking: Asking, prompt: &str, candidates: Vec<String>) {
        self.minibuffer = Some(Minibuffer::new(prompt, candidates));
        self.asking = asking;
        self.echo.clear();
    }

    pub(super) fn open_extended_command(&mut self) {
        let names = COMMAND_NAMES
            .iter()
            .chain(APP_COMMANDS.iter())
            .map(|name| (*name).to_owned())
            .collect();
        self.ask(Asking::Command, english(Text::ExtendedCommand), names);
    }

    fn run_command(&mut self, name: &str) {
        let outcome = self
            .dispatcher
            .run_named(name, &mut self.current.buffer, &mut self.ring);
        match outcome {
            Outcome::Other(other) => self.run_other(&other),
            outcome => self.echo = echo_of(&outcome),
        }
    }

    fn accept(&mut self, minibuffer: Minibuffer, choice: Option<String>) {
        let asking = std::mem::replace(&mut self.asking, Asking::Command);
        let choice = match asking {
            Asking::File(..) | Asking::Line | Asking::Char | Asking::ReplaceFrom => choice
                .or_else(|| Some(minibuffer.input().to_owned()).filter(|input| !input.is_empty())),
            Asking::ReplaceTo(_) => Some(minibuffer.input().to_owned()),
            _ => choice,
        };
        match (asking, choice) {
            (Asking::Command, Some(name)) => self.run_command(&name),
            (Asking::File(directory, purpose), Some(name)) => {
                self.accept_file(&directory, &name, purpose);
            }
            (Asking::Buffer, Some(name)) => self.switch_to(&name),
            (Asking::Kill, Some(name)) => self.kill_buffer(&name),
            (Asking::KillChanged(name), Some(answer)) => self.confirm_kill(&name, &answer),
            (Asking::Revert, Some(answer)) => self.confirm_revert(&answer),
            (Asking::ProjectFile(root), Some(name)) => {
                self.accept_file(&root, &name, Purpose::Visit);
            }
            (Asking::ReplaceFrom, Some(from)) => self.ask_replacement(from),
            (Asking::ReplaceTo(from), Some(to)) => self.start_replace(from, to),
            (Asking::Line, Some(input)) => {
                if !self.goto_line(&input) {
                    self.minibuffer = Some(minibuffer);
                    self.asking = Asking::Line;
                }
            }
            (Asking::Char, Some(input)) => {
                if !self.goto_char(&input) {
                    self.minibuffer = Some(minibuffer);
                    self.asking = Asking::Char;
                }
            }
            (asking, None) => {
                self.minibuffer = Some(minibuffer);
                self.asking = asking;
            }
        }
    }

    pub(super) fn press_in_minibuffer(&mut self, mut minibuffer: Minibuffer, key: Key) {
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
                let choice = minibuffer.choice().map(str::to_owned);
                self.accept(minibuffer, choice);
                return;
            }
            Action::AcceptInput => {
                let input = minibuffer.input().to_owned();
                let choice = Some(input).filter(|input| !input.is_empty());
                self.accept(minibuffer, choice);
                return;
            }
            Action::Quit => {
                english(Text::Quit).clone_into(&mut self.echo);
                return;
            }
            Action::Ignore => {}
        }
        self.minibuffer = Some(minibuffer);
    }

    #[must_use]
    pub fn prompt_line(&self) -> Option<String> {
        let minibuffer = self.minibuffer.as_ref()?;
        if matches!(
            self.asking,
            Asking::Line | Asking::Char | Asking::ReplaceFrom | Asking::ReplaceTo(_)
        ) {
            return Some(format!("{}{}", minibuffer.prompt(), minibuffer.input()));
        }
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
