use std::path::Path;

pub mod disk;
pub mod memory;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FileError {
    NotFound,
    NotText,
    Denied,
    Other(String),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Entry {
    pub name: String,
    pub directory: bool,
}

pub trait FileSystem {
    fn read(&self, path: &Path) -> Result<String, FileError>;
    fn write(&mut self, path: &Path, text: &str) -> Result<(), FileError>;
    fn list(&self, directory: &Path) -> Result<Vec<Entry>, FileError>;
}
