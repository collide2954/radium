use std::path::{Path, PathBuf};

use radium_files::FileSystem;

#[cfg(test)]
mod tests;

pub const MARKERS: [&str; 2] = ["pixi.toml", ".git"];
pub const LIMIT: usize = 20_000;

fn has_marker(files: &dyn FileSystem, folder: &Path) -> bool {
    files.list(folder).is_ok_and(|entries| {
        entries
            .iter()
            .any(|entry| MARKERS.contains(&entry.name.as_str()))
    })
}

#[must_use]
pub fn find_root(files: &dyn FileSystem, start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|folder| has_marker(files, folder))
        .map(Path::to_path_buf)
}

fn joined(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

#[must_use]
pub fn project_files(files: &dyn FileSystem, root: &Path, limit: usize) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending = vec![String::new()];
    while let Some(folder) = pending.pop() {
        if found.len() >= limit {
            break;
        }
        let Ok(entries) = files.list(&root.join(&folder)) else {
            continue;
        };
        for entry in entries {
            let relative = joined(&folder, &entry.name);
            if entry.directory {
                if !entry.name.starts_with('.') {
                    pending.push(relative);
                }
            } else if found.len() < limit {
                found.push(relative);
            }
        }
    }
    found.sort();
    found
}
