use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::{Entry, FileError, FileSystem};

#[cfg(test)]
mod tests;

#[derive(Default)]
pub struct MemoryFiles {
    files: BTreeMap<PathBuf, String>,
    denied: BTreeSet<PathBuf>,
}

impl MemoryFiles {
    #[must_use]
    pub fn new() -> MemoryFiles {
        MemoryFiles::default()
    }

    pub fn deny(&mut self, path: &Path) {
        self.denied.insert(path.to_path_buf());
    }
}

impl FileSystem for MemoryFiles {
    fn read(&self, path: &Path) -> Result<String, FileError> {
        if self.denied.contains(path) {
            return Err(FileError::Denied);
        }
        self.files.get(path).cloned().ok_or(FileError::NotFound)
    }

    fn write(&mut self, path: &Path, text: &str) -> Result<(), FileError> {
        if self.denied.contains(path) {
            return Err(FileError::Denied);
        }
        self.files.insert(path.to_path_buf(), text.to_owned());
        Ok(())
    }

    fn list(&self, directory: &Path) -> Result<Vec<Entry>, FileError> {
        let mut found: BTreeMap<String, bool> = BTreeMap::new();
        for path in self.files.keys() {
            let Ok(rest) = path.strip_prefix(directory) else {
                continue;
            };
            let mut parts = rest.components();
            if let Some(first) = parts.next() {
                let name = first.as_os_str().to_string_lossy().into_owned();
                let deeper = parts.next().is_some();
                let slot = found.entry(name).or_insert(false);
                *slot = *slot || deeper;
            }
        }
        if found.is_empty() {
            return Err(FileError::NotFound);
        }
        Ok(found
            .into_iter()
            .map(|(name, directory)| Entry { name, directory })
            .collect())
    }
}
