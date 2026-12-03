use std::fs;
use std::path::PathBuf;

use super::DiskFiles;
use crate::{Entry, FileError, FileSystem};

fn scratch_folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("radium-files-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn reads_writes_and_lists_real_files() {
    let folder = scratch_folder("round");
    let mut files = DiskFiles;
    files.write(&folder.join("b.R"), "y <- 2\n").unwrap();
    fs::create_dir(folder.join("R")).unwrap();
    assert_eq!(files.read(&folder.join("b.R")), Ok("y <- 2\n".to_owned()));
    assert_eq!(
        files.list(&folder),
        Ok(vec![
            Entry {
                name: "R".to_owned(),
                directory: true
            },
            Entry {
                name: "b.R".to_owned(),
                directory: false
            },
        ])
    );
    fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn names_the_errors() {
    let folder = scratch_folder("errors");
    let files = DiskFiles;
    assert_eq!(files.read(&folder.join("none.R")), Err(FileError::NotFound));
    assert_eq!(files.list(&folder.join("none")), Err(FileError::NotFound));
    fs::write(folder.join("binary"), [0xFF, 0xFE, 0x00]).unwrap();
    assert_eq!(files.read(&folder.join("binary")), Err(FileError::NotText));
    assert!(matches!(
        files.read(&folder),
        Err(FileError::Other(_) | FileError::Denied)
    ));
    fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn maps_each_error_kind() {
    use std::io::{Error, ErrorKind};

    use super::error_of;

    assert_eq!(
        error_of(&Error::from(ErrorKind::NotFound)),
        FileError::NotFound
    );
    assert_eq!(
        error_of(&Error::from(ErrorKind::PermissionDenied)),
        FileError::Denied
    );
    assert_eq!(
        error_of(&Error::from(ErrorKind::InvalidData)),
        FileError::NotText
    );
    assert!(matches!(
        error_of(&Error::from(ErrorKind::Interrupted)),
        FileError::Other(_)
    ));
}
