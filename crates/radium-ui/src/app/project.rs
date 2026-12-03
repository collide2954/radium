use radium_project::project::{LIMIT, find_root, project_files};

use super::{App, Asking};
use crate::strings::{Text, english, fill};

#[cfg(test)]
mod tests;

pub const PROJECT_FIND_FILE: &str = "project-find-file";

impl App {
    pub(super) fn open_project_file(&mut self) {
        let start = self.default_directory();
        let root = find_root(self.files.as_ref(), &start).unwrap_or(start);
        let names = project_files(self.files.as_ref(), &root, LIMIT);
        let prompt = fill(
            english(Text::ProjectFile),
            &[("root", &root.display().to_string())],
        );
        self.ask(Asking::ProjectFile(root), &prompt, names);
    }
}
