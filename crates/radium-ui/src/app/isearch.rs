use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};
use radium_search::isearch::Isearch;
use radium_search::matching::insensitive;
use radium_search::search::find_all;

use super::App;
use crate::strings::{Text, english, fill};

#[cfg(test)]
mod tests;

pub const ISEARCH_FORWARD: &str = "isearch-forward";
pub const ISEARCH_BACKWARD: &str = "isearch-backward";

enum Action {
    Add(char),
    Repeat(bool),
    Back,
    Exit,
    Quit,
    Other,
}

fn action_of(key: Key) -> Action {
    let modifiers = key.modifiers();
    let plain = modifiers == Modifiers::NONE;
    let control = modifiers == Modifiers::CONTROL;
    match key.code() {
        KeyCode::Char(letter) if plain => Action::Add(letter),
        KeyCode::Named(NamedKey::Space) if plain => Action::Add(' '),
        KeyCode::Char('s') if control => Action::Repeat(true),
        KeyCode::Char('r') if control => Action::Repeat(false),
        KeyCode::Char('g') if control => Action::Quit,
        KeyCode::Named(NamedKey::Backspace) if plain => Action::Back,
        KeyCode::Named(NamedKey::Return) if plain => Action::Exit,
        _ => Action::Other,
    }
}

impl App {
    pub(super) fn open_search(&mut self, forward: bool) {
        self.search = Some(Isearch::new(self.current.buffer.point(), forward));
        self.echo.clear();
    }

    fn repeat_search(&mut self, search: &mut Isearch, text: &[u8], forward: bool) {
        if search.string().is_empty() && !self.last_search.is_empty() {
            if search.step().forward != forward {
                search.repeat(text, forward);
            }
            search.add(text, &self.last_search);
        } else {
            search.repeat(text, forward);
        }
    }

    pub(super) fn press_in_search(&mut self, mut search: Isearch, key: Key) {
        let text = self.text();
        let bytes = text.as_bytes();
        match action_of(key) {
            Action::Add(letter) => {
                let mut encoded = [0; 4];
                search.add(bytes, letter.encode_utf8(&mut encoded).as_bytes());
            }
            Action::Repeat(forward) => self.repeat_search(&mut search, bytes, forward),
            Action::Back => {
                let _earlier = search.back();
            }
            Action::Quit if search.step().found => {
                let _moved = self.current.buffer.goto(search.start());
                english(Text::Quit).clone_into(&mut self.echo);
                return;
            }
            Action::Quit => search.recover(),
            Action::Exit => {
                self.finish_search(&search);
                return;
            }
            Action::Other => {
                self.finish_search(&search);
                self.dispatch(key);
                return;
            }
        }
        let _moved = self.current.buffer.goto(search.step().point);
        self.search = Some(search);
    }

    pub(super) fn finish_search(&mut self, search: &Isearch) {
        if !search.string().is_empty() {
            search.string().clone_into(&mut self.last_search);
        }
        let buffer = &mut self.current.buffer;
        let point = buffer.point();
        let start = search.start();
        if point != start && !buffer.active() && buffer.goto(start) {
            buffer.set_mark();
            buffer.deactivate_mark();
            let _moved = buffer.goto(point);
            english(Text::MarkSaved).clone_into(&mut self.echo);
        }
    }

    pub(super) fn lazy_matches(&self) -> Vec<(usize, usize)> {
        let Some(search) = self.search.as_ref() else {
            return Vec::new();
        };
        let rope = self.current.buffer.document().rope();
        let top = self.top_line();
        let from = rope.line_start(top).unwrap_or(0);
        let to = rope
            .line_start(top.saturating_add(self.rows()))
            .unwrap_or(rope.len());
        let string = search.string();
        let text = self.text();
        find_all(text.as_bytes(), string, insensitive(string), from, to)
            .into_iter()
            .map(|at| (at, at.saturating_add(string.len())))
            .collect()
    }

    #[must_use]
    pub fn search_line(&self) -> Option<String> {
        let search = self.search.as_ref()?;
        let step = search.step();
        let state = match (step.found, step.wrapped) {
            (true, false) => "",
            (true, true) => english(Text::Wrapped),
            (false, false) => english(Text::Failing),
            (false, true) => english(Text::FailingWrapped),
        };
        let direction = if step.forward {
            ""
        } else {
            english(Text::Backward)
        };
        Some(fill(
            english(Text::Isearch),
            &[
                ("state", state),
                ("direction", direction),
                ("string", &String::from_utf8_lossy(search.string())),
            ],
        ))
    }
}
