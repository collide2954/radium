use std::path::{Path, PathBuf};

use radium_files::FileSystem;
use radium_files::memory::MemoryFiles;
use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};

use crate::app::App;
use crate::strings::{Text, english};

fn project() -> App {
    let mut files = MemoryFiles::new();
    files.write(Path::new("/p/a.R"), "x <- 1\n").unwrap();
    files.write(Path::new("/p/R/b.R"), "y <- 2\n").unwrap();
    files.deny(Path::new("/p/secret.R"));
    App::with_files(Box::new(files), PathBuf::from("/p"))
}

fn control(letter: char) -> Key {
    Key::new(Modifiers::CONTROL, KeyCode::Char(letter))
}

fn typed(app: &mut App, text: &str) {
    for letter in text.chars() {
        app.press(Key::plain(KeyCode::Char(letter)));
    }
}

fn enter(app: &mut App) {
    app.press(Key::plain(KeyCode::Named(NamedKey::Return)));
}

fn find_file(app: &mut App, name: &str) {
    app.press(control('x'));
    app.press(control('f'));
    typed(app, name);
    enter(app);
}

fn kill_buffer(app: &mut App) {
    app.press(control('x'));
    app.press(Key::plain(KeyCode::Char('k')));
}

fn write_file(app: &mut App, name: &str) {
    app.press(control('x'));
    app.press(control('w'));
    typed(app, name);
    enter(app);
}

#[test]
fn kills_the_current_buffer_and_makes_a_new_scratch() {
    let mut app = project();
    find_file(&mut app, "a.R");
    kill_buffer(&mut app);
    assert_eq!(app.prompt_line(), Some("1/2 Kill buffer: ".to_owned()));
    enter(&mut app);
    assert_eq!(app.title(), "*scratch* - radium");
    kill_buffer(&mut app);
    typed(&mut app, "scratch");
    enter(&mut app);
    assert_eq!(app.title(), "*scratch* - radium");
    assert_eq!(app.text(), english(Text::ScratchText));
}

#[test]
fn asks_before_it_kills_a_changed_file_buffer() {
    let mut app = project();
    find_file(&mut app, "a.R");
    typed(&mut app, "z");
    kill_buffer(&mut app);
    enter(&mut app);
    assert_eq!(
        app.prompt_line(),
        Some("1/2 Buffer a.R modified; kill anyway? ".to_owned())
    );
    typed(&mut app, "no");
    enter(&mut app);
    assert_eq!(app.title(), "a.R - radium");
    kill_buffer(&mut app);
    enter(&mut app);
    enter(&mut app);
    assert_eq!(app.title(), "*scratch* - radium");
}

#[test]
fn kills_another_buffer_by_its_name() {
    let mut app = project();
    find_file(&mut app, "a.R");
    find_file(&mut app, "R/");
    typed(&mut app, "b.R");
    enter(&mut app);
    kill_buffer(&mut app);
    typed(&mut app, "a.R");
    enter(&mut app);
    assert_eq!(app.title(), "b.R - radium");
    app.press(control('x'));
    app.press(Key::plain(KeyCode::Char('b')));
    assert_eq!(app.shown_candidates().len(), 2);
}

#[test]
fn writes_the_buffer_to_a_new_file() {
    let mut app = project();
    write_file(&mut app, "R/");
    assert!(app.prompt_line().unwrap().contains("Write file: "));
    typed(&mut app, "w.R");
    enter(&mut app);
    assert_eq!(app.title(), "w.R - radium");
    assert!(app.echo().starts_with("Wrote "), "{}", app.echo());
    assert!(
        app.mode_line().starts_with("--  w.R"),
        "{}",
        app.mode_line()
    );
    let written = app.files().read(Path::new("/p/R/w.R"));
    assert_eq!(written, Ok(english(Text::ScratchText).to_owned()));
}

#[test]
fn keeps_the_name_when_it_writes_a_file_of_the_same_name() {
    let mut app = project();
    find_file(&mut app, "a.R");
    write_file(&mut app, "R/");
    typed(&mut app, "a.R");
    app.press(Key::new(Modifiers::META, KeyCode::Named(NamedKey::Return)));
    assert_eq!(app.title(), "a.R - radium");
    write_file(&mut app, "../");
    typed(&mut app, "secret.R");
    enter(&mut app);
    assert!(
        app.echo().starts_with("Permission denied: "),
        "{}",
        app.echo()
    );
    assert_eq!(app.title(), "a.R - radium");
}
