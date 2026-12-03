use crate::strings::{Text, english};

use super::App;
use super::Mode;

pub(super) const READ_ONLY_MODE: &str = "read-only-mode";

impl App {
    pub(super) fn toggle_read_only(&mut self) {
        let text = if self.current.mode == Mode::Directory {
            Text::ReadOnly
        } else if self.current.read_only {
            self.current.read_only = false;
            Text::ReadOnlyDisabled
        } else {
            self.current.read_only = true;
            Text::ReadOnlyEnabled
        };
        english(text).clone_into(&mut self.echo);
    }
}

#[cfg(test)]
mod tests;
