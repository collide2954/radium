use std::path::{Path, PathBuf};

use radium_files::FileSystem as _;
use radium_files::memory::MemoryFiles;
use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};

use crate::app::App;

fn folder() -> App {
    let mut files = MemoryFiles::new();
    assert!(files.write(Path::new("/p/a.R"), "x <- 1\n").is_ok());
    assert!(files.write(Path::new("/p/R/b.R"), "y\n").is_ok());
    App::with_files(Box::new(files), PathBuf::from("/p"))
}

fn plain(letter: char) -> Key {
    Key::plain(KeyCode::Char(letter))
}

fn dired(app: &mut App) {
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(plain('d'));
}

fn shown(path: &str) -> String {
    Path::new(path).display().to_string()
}

#[test]
fn lists_a_folder_and_visits_its_entries() {
    let mut app = folder();
    dired(&mut app);
    let root = shown("/p");
    assert_eq!(app.text(), format!("  {root}:\n  ../\n  R/\n  a.R\n"));
    assert!(app.mode_line().contains("Dired"));
    assert_eq!(app.current.buffer.point(), root.len() + 6);
    app.press(plain('n'));
    app.press(Key::plain(KeyCode::Named(NamedKey::Return)));
    let inner = Path::new("/p").join("R").display().to_string();
    assert_eq!(app.text(), format!("  {inner}:\n  ../\n  b.R\n"));
    app.press(plain('^'));
    assert_eq!(app.text(), format!("  {root}:\n  ../\n  R/\n  a.R\n"));
    app.press(plain('n'));
    app.press(Key::plain(KeyCode::Named(NamedKey::Return)));
    assert_eq!(app.text(), "x <- 1\n");
    dired(&mut app);
    app.press(plain('p'));
    app.press(plain('p'));
    app.press(Key::plain(KeyCode::Named(NamedKey::Return)));
    assert_eq!(app.text(), format!("  {}:\n  p/\n", shown("/")));
}

#[test]
fn refuses_edits_and_quits_the_window() {
    let mut app = folder();
    dired(&mut app);
    let listing = app.text();
    app.press(plain('x'));
    assert_eq!(app.echo(), "Buffer is read-only");
    app.press(Key::plain(KeyCode::Named(NamedKey::Tab)));
    assert_eq!(app.text(), listing);
    app.press(plain('g'));
    app.press(plain('p'));
    assert_eq!(app.text(), listing);
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(plain('d'));
    assert_eq!(app.text(), listing);
    app.press(plain('q'));
    assert!(app.mode_line().contains("*scratch*"));
}

#[test]
fn stays_at_the_top_and_keeps_the_last_window() {
    let mut app = App::with_files(Box::new(MemoryFiles::new()), PathBuf::from("/"));
    dired(&mut app);
    let listing = app.text();
    app.press(plain('p'));
    app.press(Key::plain(KeyCode::Named(NamedKey::Return)));
    app.press(plain('^'));
    app.others.clear();
    app.press(plain('q'));
    assert_eq!(app.text(), listing);
    assert!(app.mode_line().contains("Dired"));
}
