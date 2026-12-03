use std::path::Path;

use radium_files::FileError;
use radium_mode::mode::Mode;

use super::visits::{problem, shown};
use super::{App, Purpose};
use crate::strings::{Text, english, fill};

#[cfg(test)]
mod tests;

pub const INSERT_FILE: &str = "insert-file";

impl App {
    pub(super) fn open_insert_file(&mut self) {
        if self.current.mode == Mode::Directory {
            english(Text::ReadOnly).clone_into(&mut self.echo);
            return;
        }
        let directory = self.default_directory();
        self.open_file_prompt(directory, Purpose::Insert);
    }

    pub(super) fn insert_file(&mut self, path: &Path) {
        let text = match self.files.read(path) {
            Ok(text) => text,
            Err(FileError::NotFound) => {
                self.echo = fill(english(Text::NoInputFile), &[("path", &shown(path))]);
                return;
            }
            Err(error) => {
                self.echo = problem(&error, path, Text::CannotOpen);
                return;
            }
        };
        let point = self.current.buffer.point();
        if self.current.buffer.insert(&text).is_ok() {
            self.current.buffer.set_mark();
            self.current.buffer.deactivate_mark();
            let _back = self.current.buffer.goto(point);
        }
    }
}
