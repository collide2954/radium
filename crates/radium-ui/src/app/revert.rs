use std::path::Path;

use radium_files::FileError;
use radium_mode::mode::Mode;

use super::visits::{problem, shown};
use super::{App, Asking};
use crate::strings::{Text, english, fill};

#[cfg(test)]
mod tests;

pub const REVERT_BUFFER: &str = "revert-buffer";
pub const REVERT_BUFFER_QUICK: &str = "revert-buffer-quick";

impl App {
    pub(super) fn open_revert(&mut self, quick: bool) {
        let Some(path) = self.current.path.clone() else {
            english(Text::NoRevertFile).clone_into(&mut self.echo);
            return;
        };
        if self.current.mode == Mode::Directory {
            self.refresh_dired(&path);
        } else if quick && !self.current.modified() {
            self.revert_from(&path);
        } else {
            let prompt = fill(english(Text::RevertBuffer), &[("path", &shown(&path))]);
            let answers = vec![english(Text::Yes).to_owned(), english(Text::No).to_owned()];
            self.ask(Asking::Revert, &prompt, answers);
        }
    }

    pub(super) fn confirm_revert(&mut self, answer: &str) {
        if let Some(path) = self
            .current
            .path
            .clone()
            .filter(|_| answer == english(Text::Yes))
        {
            self.revert_from(&path);
        }
    }

    fn revert_from(&mut self, path: &Path) {
        let text = match self.files.read(path) {
            Ok(text) => text,
            Err(FileError::NotFound) => {
                self.echo = fill(english(Text::FileGone), &[("path", &shown(path))]);
                return;
            }
            Err(error) => {
                self.echo = problem(&error, path, Text::CannotOpen);
                return;
            }
        };
        let point = self.current.buffer.point();
        let old = self.text();
        if old != text {
            let _changed = self.current.buffer.change(0, old.len(), &text);
        }
        let mut at = point.min(text.len());
        while !text.is_char_boundary(at) {
            at -= 1;
        }
        let _moved = self.current.buffer.goto(at);
        self.current.saved = text;
    }
}
