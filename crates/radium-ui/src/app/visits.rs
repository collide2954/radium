use std::path::{MAIN_SEPARATOR, Path, PathBuf};

use radium_buffer::buffer::Buffer;
use radium_files::FileError;
use radium_mode::mode::{Mode, mode_of};
use radium_window::window::Window;

use super::scroll::DEFAULT_ROWS;
use super::{App, Asking, Purpose, Visit};
use crate::strings::{Text, english, fill};

#[cfg(test)]
mod tests;

pub const FIND_FILE: &str = "find-file";
pub const SAVE_BUFFER: &str = "save-buffer";
pub const SWITCH_TO_BUFFER: &str = "switch-to-buffer";
pub(super) const PARENT: &str = "../";
pub(super) const FOLDER_MARK: char = '/';

pub(super) fn shown(path: &Path) -> String {
    path.display().to_string()
}

fn folder_text(directory: &Path) -> String {
    let text = shown(directory);
    if text.is_empty() || text.ends_with(['/', '\\']) {
        text
    } else {
        format!("{text}{MAIN_SEPARATOR}")
    }
}

pub(super) fn problem(error: &FileError, path: &Path, failing: Text) -> String {
    let path = shown(path);
    let path = path.as_str();
    match error {
        FileError::NotFound => fill(english(Text::NoFolder), &[("path", path)]),
        FileError::NotText => fill(english(Text::NotText), &[("path", path)]),
        FileError::Denied => fill(english(Text::Denied), &[("path", path)]),
        FileError::Other(reason) => fill(english(failing), &[("path", path), ("reason", reason)]),
    }
}

impl App {
    pub(super) fn default_directory(&self) -> PathBuf {
        if self.current.mode == Mode::Directory
            && let Some(directory) = &self.current.path
        {
            return directory.clone();
        }
        self.current
            .path
            .as_deref()
            .and_then(Path::parent)
            .map_or_else(|| self.directory.clone(), Path::to_path_buf)
    }

    pub(super) fn open_file_prompt(&mut self, directory: PathBuf, purpose: Purpose) {
        let parent = directory.parent().map(|_| PARENT.to_owned());
        let entries = self.files.list(&directory).unwrap_or_default();
        let names = entries.into_iter().map(|entry| {
            if entry.directory {
                format!("{}{FOLDER_MARK}", entry.name)
            } else {
                entry.name
            }
        });
        let candidates = parent.into_iter().chain(names).collect();
        let template = match purpose {
            Purpose::Visit => Text::FindFile,
            Purpose::Write => Text::WriteFile,
            Purpose::Insert => Text::InsertFile,
        };
        let prompt = fill(
            english(template),
            &[("directory", &folder_text(&directory))],
        );
        self.ask(Asking::File(directory, purpose), &prompt, candidates);
    }

    pub(super) fn accept_file(&mut self, directory: &Path, name: &str, purpose: Purpose) {
        if name == PARENT {
            let parent = directory.parent().unwrap_or(directory);
            self.open_file_prompt(parent.to_path_buf(), purpose);
            return;
        }
        let path = directory.join(name.trim_end_matches(FOLDER_MARK));
        if name.ends_with(FOLDER_MARK) {
            self.open_file_prompt(path, purpose);
        } else if purpose == Purpose::Write {
            self.write_to(path);
        } else if purpose == Purpose::Insert {
            self.insert_file(&path);
        } else {
            self.visit_file(path);
        }
    }

    fn write_to(&mut self, path: PathBuf) {
        let text = self.current.buffer.document().rope().to_text();
        if let Err(error) = self.files.write(&path, &text) {
            self.echo = problem(&error, &path, Text::CannotWrite);
            return;
        }
        let base = path
            .file_name()
            .map_or_else(|| shown(&path), |name| name.to_string_lossy().into_owned());
        if base != self.current.buffer.name() {
            let name = self.unique_name(&path);
            self.current.buffer.rename(&name);
        }
        self.current.mode = mode_of(&base);
        self.echo = fill(english(Text::Wrote), &[("path", &shown(&path))]);
        self.current.path = Some(path);
        self.current.saved = text;
    }

    pub(super) fn visit_file(&mut self, path: PathBuf) {
        if self.current.path.as_ref() == Some(&path) {
            return;
        }
        let found = self
            .others
            .iter()
            .position(|visit| visit.path.as_ref() == Some(&path));
        if let Some(index) = found {
            let visit = self.others.remove(index);
            self.make_current(visit);
            return;
        }
        let text = match self.files.read(&path) {
            Ok(text) => text,
            Err(FileError::NotFound) => {
                english(Text::NewFile).clone_into(&mut self.echo);
                String::new()
            }
            Err(error) => {
                self.echo = problem(&error, &path, Text::CannotOpen);
                return;
            }
        };
        let name = self.unique_name(&path);
        let mode = path
            .file_name()
            .map_or(Mode::Text, |file| mode_of(&file.to_string_lossy()));
        let buffer = Buffer::new(&name, &text);
        self.make_current(Visit {
            buffer,
            path: Some(path),
            saved: text,
            mode,
            window: Window::new(DEFAULT_ROWS),
            read_only: false,
        });
    }

    fn has_buffer(&self, name: &str) -> bool {
        self.current.buffer.name() == name
            || self.others.iter().any(|visit| visit.buffer.name() == name)
    }

    pub(super) fn unique_name(&self, path: &Path) -> String {
        let base = path
            .file_name()
            .map_or_else(|| shown(path), |name| name.to_string_lossy().into_owned());
        let mut name = base.clone();
        let mut count = 1_usize;
        while self.has_buffer(&name) {
            count = count.saturating_add(1);
            let number = count.to_string();
            name = fill(english(Text::Twin), &[("name", &base), ("count", &number)]);
        }
        name
    }

    pub(super) fn make_current(&mut self, visit: Visit) {
        let old = std::mem::replace(&mut self.current, visit);
        self.others.insert(0, old);
    }

    pub(super) fn save(&mut self) {
        let Some(path) = self.current.path.clone() else {
            let name = self.current.buffer.name();
            self.echo = fill(english(Text::NoFile), &[("buffer", name)]);
            return;
        };
        if !self.current.modified() {
            english(Text::NoChanges).clone_into(&mut self.echo);
            return;
        }
        let text = self.current.buffer.document().rope().to_text();
        match self.files.write(&path, &text) {
            Ok(()) => {
                self.current.saved = text;
                self.echo = fill(english(Text::Wrote), &[("path", &shown(&path))]);
            }
            Err(error) => self.echo = problem(&error, &path, Text::CannotWrite),
        }
    }

    pub(super) fn open_switch_buffer(&mut self) {
        let others = self.others.iter().map(|visit| visit.buffer.name());
        let names = others
            .chain(std::iter::once(self.current.buffer.name()))
            .map(str::to_owned)
            .collect();
        self.ask(Asking::Buffer, english(Text::SwitchBuffer), names);
    }

    pub(super) fn switch_to(&mut self, name: &str) {
        let found = self
            .others
            .iter()
            .position(|visit| visit.buffer.name() == name);
        if let Some(index) = found {
            let visit = self.others.remove(index);
            self.make_current(visit);
        }
    }
}
