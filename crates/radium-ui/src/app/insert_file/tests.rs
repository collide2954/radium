use std::path::{Path, PathBuf};

use radium_files::FileSystem;
use radium_files::memory::MemoryFiles;
use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};

use crate::app::App;

fn shown(name: &str) -> String {
    PathBuf::from("/p").join(name).display().to_string()
}

fn visiting() -> App {
    let mut files = MemoryFiles::new();
    assert!(files.write(Path::new("/p/a.R"), "x <- 1\n").is_ok());
    assert!(files.write(Path::new("/p/b.R"), "y <- 2\n").is_ok());
    files.deny(Path::new("/p/secret.R"));
    let mut app = App::with_files(Box::new(files), PathBuf::from("/p"));
    app.visit_file(PathBuf::from("/p/a.R"));
    app
}

fn insert_file(app: &mut App, name: &str) {
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('i')));
    for letter in name.chars() {
        app.press(Key::plain(KeyCode::Char(letter)));
    }
    app.press(Key::plain(KeyCode::Named(NamedKey::Return)));
}

#[test]
fn inserts_a_file_before_the_point() {
    let mut app = visiting();
    assert!(app.current.buffer.goto(7));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('i')));
    let prompt = app.prompt_line().unwrap_or_default();
    assert!(prompt.contains("Insert file: "), "{prompt}");
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('g')));
    insert_file(&mut app, "b.R");
    assert_eq!(app.text(), "x <- 1\ny <- 2\n");
    assert_eq!(app.current.buffer.point(), 7);
    assert_eq!(app.current.buffer.mark(), Some(14));
    assert!(app.current.modified());
}

#[test]
fn reports_files_that_cannot_be_read() {
    let mut app = visiting();
    insert_file(&mut app, "none.R");
    assert_eq!(
        app.echo(),
        format!(
            "Opening input file: No such file or directory, {}",
            shown("none.R")
        )
    );
    insert_file(&mut app, "secret.R");
    assert_eq!(
        app.echo(),
        format!("Permission denied: {}", shown("secret.R"))
    );
    assert_eq!(app.text(), "x <- 1\n");
}

#[test]
fn refuses_a_directory_buffer() {
    let mut app = visiting();
    app.current.read_only = true;
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('i')));
    assert_eq!(app.echo(), "Buffer is read-only");
    assert_eq!(app.prompt_line(), None);
}
