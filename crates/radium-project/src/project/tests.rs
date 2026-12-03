use std::path::{Path, PathBuf};

use radium_files::FileSystem;
use radium_files::memory::MemoryFiles;

use super::{find_root, project_files};

fn files(paths: &[&str]) -> MemoryFiles {
    let mut files = MemoryFiles::new();
    for path in paths {
        let written = files.write(Path::new(path), "x");
        assert!(written.is_ok());
    }
    files
}

#[test]
fn finds_the_nearest_folder_with_a_marker() {
    let files = files(&[
        "/work/app/pixi.toml",
        "/work/app/R/model.R",
        "/work/.git/HEAD",
        "/work/notes.md",
    ]);
    assert_eq!(
        find_root(&files, Path::new("/work/app/R")),
        Some(PathBuf::from("/work/app"))
    );
    assert_eq!(
        find_root(&files, Path::new("/work")),
        Some(PathBuf::from("/work"))
    );
    assert_eq!(find_root(&files, Path::new("/other")), None);
}

#[test]
fn lists_the_files_below_the_root_without_hidden_folders() {
    let files = files(&[
        "/work/app/pixi.toml",
        "/work/app/R/model.R",
        "/work/app/R/plot.R",
        "/work/app/.pixi/envs/lib.R",
        "/work/app/.lintr",
        "/work/app/README.md",
    ]);
    assert_eq!(
        project_files(&files, Path::new("/work/app"), 100),
        [".lintr", "R/model.R", "R/plot.R", "README.md", "pixi.toml"]
    );
    assert_eq!(project_files(&files, Path::new("/work/app"), 2).len(), 2);
    assert_eq!(
        project_files(&files, Path::new("/none"), 100),
        Vec::<String>::new()
    );
}
