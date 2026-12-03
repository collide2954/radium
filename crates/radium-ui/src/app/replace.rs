use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};
use radium_mode::mode::Mode;
use radium_search::matching::insensitive;
use radium_search::search::find_forward;

use super::{App, Asking};
use crate::strings::{Text, english, fill};

mod casing;

#[cfg(test)]
mod tests;

pub const QUERY_REPLACE: &str = "query-replace";

pub(super) struct Replace {
    from: String,
    to: String,
    insensitive: bool,
    span: (usize, usize),
    count: usize,
}

impl Replace {
    pub(super) fn span(&self) -> (usize, usize) {
        self.span
    }
}

enum Answer {
    Act,
    Skip,
    All,
    ActAndExit,
    Exit,
    Other,
}

fn answer_of(key: Key) -> Answer {
    let plain = key.modifiers() == Modifiers::NONE;
    let control = key.modifiers() == Modifiers::CONTROL;
    match key.code() {
        KeyCode::Char('y') | KeyCode::Named(NamedKey::Space) if plain => Answer::Act,
        KeyCode::Char('n') | KeyCode::Named(NamedKey::Backspace | NamedKey::Delete) if plain => {
            Answer::Skip
        }
        KeyCode::Char('!') if plain => Answer::All,
        KeyCode::Char('.') if plain => Answer::ActAndExit,
        KeyCode::Char('q') | KeyCode::Named(NamedKey::Return) if plain => Answer::Exit,
        KeyCode::Char('g') if control => Answer::Exit,
        _ => Answer::Other,
    }
}

impl App {
    pub(super) fn open_query_replace(&mut self) {
        if self.current.mode == Mode::Directory {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        self.ask(Asking::ReplaceFrom, english(Text::QueryReplace), Vec::new());
    }

    pub(super) fn ask_replacement(&mut self, from: String) {
        let prompt = fill(english(Text::ReplaceWith), &[("from", &from)]);
        self.ask(Asking::ReplaceTo(from), &prompt, Vec::new());
    }

    pub(super) fn start_replace(&mut self, from: String, to: String) {
        let folded = insensitive(from.as_bytes());
        let replace = Replace {
            from,
            to,
            insensitive: folded,
            span: (0, 0),
            count: 0,
        };
        let point = self.current.buffer.point();
        self.next_match(replace, point);
    }

    fn find_from(&self, replace: &Replace, from: usize) -> Option<(usize, usize)> {
        let text = self.text();
        let part = replace.from.as_bytes();
        let at = find_forward(text.as_bytes(), part, replace.insensitive, from)?;
        Some((at, at + part.len()))
    }

    fn next_match(&mut self, mut replace: Replace, from: usize) {
        let Some(span) = self.find_from(&replace, from) else {
            self.finish_replace(&replace);
            return;
        };
        replace.span = span;
        let _moved = self.current.buffer.goto(span.1);
        self.echo = fill(
            english(Text::Replacing),
            &[("from", &replace.from), ("to", &replace.to)],
        );
        self.replace = Some(replace);
    }

    fn finish_replace(&mut self, replace: &Replace) {
        let template = if replace.count == 1 {
            Text::ReplacedOne
        } else {
            Text::ReplacedMany
        };
        self.echo = fill(english(template), &[("count", &replace.count.to_string())]);
    }

    fn act(&mut self, replace: &mut Replace) -> usize {
        let (start, end) = replace.span;
        let replacement = if replace.insensitive {
            let text = self.text();
            casing::transferred(text.get(start..end).unwrap_or(""), &replace.to)
        } else {
            replace.to.clone()
        };
        if !self.current.buffer.change(start, end, &replacement) {
            return end;
        }
        replace.count += 1;
        let after = start + replacement.len();
        let _moved = self.current.buffer.goto(after);
        after
    }

    fn act_on_all(&mut self, mut replace: Replace) {
        let mut after = self.act(&mut replace);
        while let Some(span) = self.find_from(&replace, after) {
            replace.span = span;
            after = self.act(&mut replace);
        }
        self.finish_replace(&replace);
    }

    pub(super) fn press_in_replace(&mut self, key: Key) -> bool {
        let Some(mut replace) = self.replace.take() else {
            return false;
        };
        match answer_of(key) {
            Answer::Act => {
                let after = self.act(&mut replace);
                self.next_match(replace, after);
            }
            Answer::Skip => {
                let after = replace.span.1;
                self.next_match(replace, after);
            }
            Answer::All => self.act_on_all(replace),
            Answer::ActAndExit => {
                let _after = self.act(&mut replace);
                self.finish_replace(&replace);
            }
            Answer::Exit => self.finish_replace(&replace),
            Answer::Other => {
                self.echo.clear();
                return false;
            }
        }
        true
    }
}
