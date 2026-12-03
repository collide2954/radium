use super::{App, Asking, scratch};
use crate::strings::{Text, english, fill};

#[cfg(test)]
mod tests;

pub const KILL_BUFFER: &str = "kill-buffer";
pub const WRITE_FILE: &str = "write-file";

impl App {
    pub(super) fn open_kill_buffer(&mut self) {
        let current = std::iter::once(self.current.buffer.name());
        let others = self.others.iter().map(|visit| visit.buffer.name());
        let names = current.chain(others).map(str::to_owned).collect();
        self.ask(Asking::Kill, english(Text::KillBuffer), names);
    }

    pub(super) fn kill_buffer(&mut self, name: &str) {
        let visits = std::iter::once(&self.current).chain(self.others.iter());
        let changed = visits
            .filter(|visit| visit.buffer.name() == name)
            .any(|visit| visit.path.is_some() && visit.modified());
        if changed {
            let prompt = fill(english(Text::KillChanged), &[("buffer", name)]);
            let answers = vec![english(Text::Yes).to_owned(), english(Text::No).to_owned()];
            self.ask(Asking::KillChanged(name.to_owned()), &prompt, answers);
        } else {
            self.remove_buffer(name);
        }
    }

    pub(super) fn confirm_kill(&mut self, name: &str, answer: &str) {
        if answer == english(Text::Yes) {
            self.remove_buffer(name);
        }
    }

    fn remove_buffer(&mut self, name: &str) {
        if self.current.buffer.name() == name {
            self.current = if self.others.is_empty() {
                scratch()
            } else {
                self.others.remove(0)
            };
        } else {
            self.others.retain(|visit| visit.buffer.name() != name);
        }
    }
}
