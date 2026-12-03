use std::fs;
use std::io;
use std::path::Path;

use crate::{Entry, FileError, FileSystem};

#[cfg(test)]
mod tests;

pub struct DiskFiles;

fn error_of(error: &io::Error) -> FileError {
    match error.kind() {
        io::ErrorKind::NotFound => FileError::NotFound,
        io::ErrorKind::PermissionDenied => FileError::Denied,
        io::ErrorKind::InvalidData => FileError::NotText,
        _ => FileError::Other(error.to_string()),
    }
}

impl FileSystem for DiskFiles {
    fn read(&self, path: &Path) -> Result<String, FileError> {
        fs::read_to_string(path).map_err(|error| error_of(&error))
    }

    fn write(&mut self, path: &Path, text: &str) -> Result<(), FileError> {
        fs::write(path, text).map_err(|error| error_of(&error))
    }

    fn list(&self, directory: &Path) -> Result<Vec<Entry>, FileError> {
        let reader = fs::read_dir(directory).map_err(|error| error_of(&error))?;
        let mut entries: Vec<Entry> = reader
            .filter_map(Result::ok)
            .map(|item| Entry {
                name: item.file_name().to_string_lossy().into_owned(),
                directory: item.file_type().is_ok_and(|kind| kind.is_dir()),
            })
            .collect();
        entries.sort_by(|left, right| left.name.cmp(&right.name));
        Ok(entries)
    }
}
