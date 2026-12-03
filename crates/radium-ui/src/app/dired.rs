use std::path::{Path, PathBuf};

use radium_buffer::buffer::Buffer;
use radium_files::Entry;
use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};
use radium_mode::mode::Mode;
use radium_window::window::Window;

use super::scroll::DEFAULT_ROWS;
use super::visits::{FOLDER_MARK, PARENT, shown};
use super::{App, Visit};

#[cfg(test)]
mod tests;

pub const DIRED: &str = "dired";
const MARGIN: &str = "  ";

enum Action {
    Visit,
    Up,
    Refresh,
    Next,
    Previous,
    Quit,
}

fn action_of(key: Key) -> Option<Action> {
    if key.modifiers() != Modifiers::NONE {
        return None;
    }
    match key.code() {
        KeyCode::Named(NamedKey::Return) => Some(Action::Visit),
        KeyCode::Char('^') => Some(Action::Up),
        KeyCode::Char('g') => Some(Action::Refresh),
        KeyCode::Char('n') | KeyCode::Named(NamedKey::Space) => Some(Action::Next),
        KeyCode::Char('p') => Some(Action::Previous),
        KeyCode::Char('q') => Some(Action::Quit),
        _ => None,
    }
}

fn listing(directory: &Path, entries: &[Entry]) -> String {
    let mut text = format!("{MARGIN}{}:\n", shown(directory));
    if directory.parent().is_some() {
        text.push_str(MARGIN);
        text.push_str(PARENT);
        text.push('\n');
    }
    for entry in entries {
        text.push_str(MARGIN);
        text.push_str(&entry.name);
        if entry.directory {
            text.push(FOLDER_MARK);
        }
        text.push('\n');
    }
    text
}

fn showing(visit: &Visit, directory: &Path) -> bool {
    visit.mode == Mode::Directory && visit.path.as_deref() == Some(directory)
}

impl App {
    fn listing_of(&self, directory: &Path) -> String {
        listing(directory, &self.files.list(directory).unwrap_or_default())
    }

    pub(super) fn open_dired(&mut self, directory: PathBuf) {
        if showing(&self.current, &directory) {
            return;
        }
        if let Some(index) = self
            .others
            .iter()
            .position(|visit| showing(visit, &directory))
        {
            let visit = self.others.remove(index);
            self.make_current(visit);
            return;
        }
        let text = self.listing_of(&directory);
        let mut buffer = Buffer::new(&self.unique_name(&directory), &text);
        let first = buffer.document().rope().line_start(1).unwrap_or(0);
        let _moved = buffer.goto(first + MARGIN.len());
        self.make_current(Visit {
            buffer,
            path: Some(directory),
            saved: text,
            mode: Mode::Directory,
            window: Window::new(DEFAULT_ROWS),
            read_only: true,
        });
    }

    pub(super) fn press_in_dired(&mut self, key: Key) -> bool {
        if self.current.mode != Mode::Directory || self.dispatcher.waiting() {
            return false;
        }
        let (Some(action), Some(directory)) = (action_of(key), self.current.path.clone()) else {
            return false;
        };
        match action {
            Action::Visit => self.visit_entry(&directory),
            Action::Up => self.open_parent(&directory),
            Action::Refresh => self.refresh_dired(&directory),
            Action::Next => {
                let _moved = self.current.buffer.next_line();
            }
            Action::Previous => {
                let _moved = self.current.buffer.previous_line();
            }
            Action::Quit => self.quit_window(),
        }
        true
    }

    fn open_parent(&mut self, directory: &Path) {
        if let Some(parent) = directory.parent() {
            self.open_dired(parent.to_path_buf());
        }
    }

    fn entry_at_point(&self) -> Option<String> {
        let line = self.point_line();
        let rope = self.current.buffer.document().rope();
        let (start, end) = (rope.line_start(line)?, rope.line_end(line)?);
        let text = self.text();
        let name = text.get(start..end)?.trim_start();
        (line > 0 && !name.is_empty()).then(|| name.to_owned())
    }

    fn visit_entry(&mut self, directory: &Path) {
        let Some(name) = self.entry_at_point() else {
            return;
        };
        if name == PARENT {
            self.open_parent(directory);
        } else if let Some(folder) = name.strip_suffix(FOLDER_MARK) {
            self.open_dired(directory.join(folder));
        } else {
            self.visit_file(directory.join(name));
        }
    }

    pub(super) fn refresh_dired(&mut self, directory: &Path) {
        let text = self.listing_of(directory);
        let point = self.current.buffer.point();
        let mut buffer = Buffer::new(self.current.buffer.name(), &text);
        let _moved = buffer.goto(point);
        self.current.buffer = buffer;
        self.current.saved = text;
    }

    fn quit_window(&mut self) {
        if self.others.is_empty() {
            return;
        }
        let next = self.others.remove(0);
        let buried = std::mem::replace(&mut self.current, next);
        self.others.push(buried);
    }
}
