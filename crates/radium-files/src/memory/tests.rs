use std::path::Path;

use super::MemoryFiles;
use crate::{Entry, FileError, FileSystem};

fn entry(name: &str, directory: bool) -> Entry {
    Entry {
        name: name.to_owned(),
        directory,
    }
}

#[test]
fn reads_what_it_writes() {
    let mut files = MemoryFiles::new();
    assert_eq!(files.read(Path::new("/a.R")), Err(FileError::NotFound));
    files.write(Path::new("/a.R"), "x <- 1\n").unwrap();
    assert_eq!(files.read(Path::new("/a.R")), Ok("x <- 1\n".to_owned()));
}

#[test]
fn lists_files_and_folders_in_name_order() {
    let mut files = MemoryFiles::new();
    files.write(Path::new("/p/b.R"), "").unwrap();
    files.write(Path::new("/p/R/a.R"), "").unwrap();
    files.write(Path::new("/p/R/c.R"), "").unwrap();
    files.write(Path::new("/p/a.toml"), "").unwrap();
    files.write(Path::new("/q.R"), "").unwrap();
    assert_eq!(
        files.list(Path::new("/p")),
        Ok(vec![
            entry("R", true),
            entry("a.toml", false),
            entry("b.R", false)
        ])
    );
    assert_eq!(files.list(Path::new("/p/R")).map(|list| list.len()), Ok(2));
    assert_eq!(files.list(Path::new("/none")), Err(FileError::NotFound));
    assert_eq!(files.list(Path::new("/q.R")), Err(FileError::NotFound));
}

#[test]
fn can_refuse_files() {
    let mut files = MemoryFiles::new();
    files.deny(Path::new("/secret.R"));
    assert_eq!(
        files.write(Path::new("/secret.R"), "x"),
        Err(FileError::Denied)
    );
    assert_eq!(files.read(Path::new("/secret.R")), Err(FileError::Denied));
}
