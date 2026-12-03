use std::path::{Path, PathBuf};

use radium_files::FileSystem;
use radium_files::memory::MemoryFiles;
use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};

use super::REVERT_BUFFER;
use crate::app::App;

fn visiting() -> App {
    let mut files = MemoryFiles::new();
    assert!(files.write(Path::new("/p/a.R"), "x <- 1\n").is_ok());
    files.deny(Path::new("/p/secret.R"));
    let mut app = App::with_files(Box::new(files), PathBuf::from("/p"));
    app.visit_file(PathBuf::from("/p/a.R"));
    app
}

fn typed(app: &mut App, text: &str) {
    for letter in text.chars() {
        app.press(Key::plain(KeyCode::Char(letter)));
    }
}

fn enter(app: &mut App) {
    app.press(Key::plain(KeyCode::Named(NamedKey::Return)));
}

fn revert_quick(app: &mut App) {
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    typed(app, "xg");
}

#[test]
fn asks_and_reverts_to_the_file() {
    let mut app = visiting();
    assert!(app.current.buffer.goto(7));
    typed(&mut app, "zz");
    app.run_other(REVERT_BUFFER);
    assert_eq!(
        app.prompt_line(),
        Some("1/2 Revert buffer from file /p/a.R? ".to_owned())
    );
    typed(&mut app, "no");
    enter(&mut app);
    assert_eq!(app.text(), "x <- 1\nzz");
    app.run_other(REVERT_BUFFER);
    enter(&mut app);
    assert_eq!(app.text(), "x <- 1\n");
    assert_eq!(app.current.buffer.point(), 7);
    assert!(!app.current.modified());
    assert!(app.current.buffer.undo());
    assert_eq!(app.text(), "x <- 1\nzz");
}

#[test]
fn reverts_an_unchanged_buffer_at_once() {
    let mut app = visiting();
    assert!(app.files.write(Path::new("/p/a.R"), "é\n").is_ok());
    assert!(app.current.buffer.goto(1));
    revert_quick(&mut app);
    assert_eq!(app.text(), "é\n");
    assert_eq!(app.current.buffer.point(), 0);
    assert_eq!(app.prompt_line(), None);
    typed(&mut app, "z");
    revert_quick(&mut app);
    assert!(app.prompt_line().is_some());
}

#[test]
fn reports_buffers_and_files_that_cannot_revert() {
    let mut app = App::new();
    revert_quick(&mut app);
    assert_eq!(
        app.echo(),
        "Buffer does not seem to be associated with any file"
    );
    let mut gone = visiting();
    gone.current.path = Some(PathBuf::from("/p/gone.R"));
    revert_quick(&mut gone);
    assert_eq!(gone.echo(), "File /p/gone.R no longer exists!");
    gone.current.path = Some(PathBuf::from("/p/secret.R"));
    revert_quick(&mut gone);
    assert_eq!(gone.echo(), "Permission denied: /p/secret.R");
}

#[test]
fn refreshes_a_directory_buffer() {
    let mut app = visiting();
    app.open_dired(PathBuf::from("/p"));
    assert!(app.files.write(Path::new("/p/new.R"), "").is_ok());
    revert_quick(&mut app);
    assert!(app.text().contains("new.R"));
}
