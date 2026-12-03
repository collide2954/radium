use std::path::{Path, PathBuf};

use radium_files::memory::MemoryFiles;
use radium_files::{Entry, FileError, FileSystem};
use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};

use crate::app::App;

fn project() -> App {
    let mut files = MemoryFiles::new();
    files.write(Path::new("/p/a.R"), "x <- 1\n").unwrap();
    files.write(Path::new("/p/R/a.R"), "y <- 2\n").unwrap();
    files.write(Path::new("/p/R/b.R"), "z <- 3\n").unwrap();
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

#[test]
fn opens_a_file_from_the_minibuffer() {
    let mut app = project();
    app.press(control('x'));
    app.press(control('f'));
    let prompt = app.prompt_line().unwrap();
    assert!(prompt.starts_with("1/3 Find file: "), "{prompt}");
    assert_eq!(
        app.shown_candidates(),
        [
            ("../".to_owned(), true),
            ("R/".to_owned(), false),
            ("a.R".to_owned(), false)
        ]
    );
    typed(&mut app, "a.R");
    enter(&mut app);
    assert_eq!(app.title(), "a.R - radium");
    assert_eq!(app.text(), "x <- 1\n");
    assert!(app.mode_line().starts_with("--  a.R"));
}

#[test]
fn walks_into_folders_and_names_twins() {
    let mut app = project();
    find_file(&mut app, "a.R");
    find_file(&mut app, "R/");
    assert!(app.prompt_line().unwrap().contains("Find file: "));
    typed(&mut app, "a.R");
    enter(&mut app);
    assert_eq!(app.title(), "a.R<2> - radium");
    assert_eq!(app.text(), "y <- 2\n");
    find_file(&mut app, "../");
    typed(&mut app, "a.R");
    enter(&mut app);
    assert_eq!(app.title(), "a.R - radium");
}

#[test]
fn creates_and_saves_a_new_file() {
    let mut app = project();
    app.press(control('x'));
    app.press(control('f'));
    typed(&mut app, "new.R");
    app.press(Key::new(Modifiers::META, KeyCode::Named(NamedKey::Return)));
    assert_eq!(app.echo(), "(New file)");
    assert_eq!(app.title(), "new.R - radium");
    typed(&mut app, "y");
    assert!(app.mode_line().starts_with("**  new.R"));
    app.press(control('x'));
    app.press(control('s'));
    assert!(app.echo().starts_with("Wrote "), "{}", app.echo());
    assert!(app.mode_line().starts_with("--  new.R"));
    app.press(control('x'));
    app.press(control('s'));
    assert_eq!(app.echo(), "(No changes need to be saved)");
    assert_eq!(app.files().read(Path::new("/p/new.R")), Ok("y".to_owned()));
}

#[test]
fn switches_between_buffers() {
    let mut app = project();
    find_file(&mut app, "a.R");
    app.press(control('x'));
    app.press(Key::plain(KeyCode::Char('b')));
    assert_eq!(
        app.shown_candidates(),
        [("*scratch*".to_owned(), true), ("a.R".to_owned(), false)]
    );
    enter(&mut app);
    assert_eq!(app.title(), "*scratch* - radium");
    find_file(&mut app, "a.R");
    assert_eq!(app.title(), "a.R - radium");
    app.press(control('x'));
    app.press(Key::plain(KeyCode::Char('b')));
    typed(&mut app, "a.R");
    enter(&mut app);
    assert_eq!(app.title(), "a.R - radium");
}

#[test]
fn tells_about_file_problems() {
    let mut app = project();
    app.press(control('x'));
    app.press(control('s'));
    assert_eq!(app.echo(), "Buffer *scratch* has no file");
    app.press(control('x'));
    app.press(control('f'));
    typed(&mut app, "secret.R");
    app.press(Key::new(Modifiers::META, KeyCode::Named(NamedKey::Return)));
    assert!(
        app.echo().starts_with("Permission denied: "),
        "{}",
        app.echo()
    );
    assert_eq!(app.title(), "*scratch* - radium");
    app.press(control('x'));
    app.press(control('f'));
    app.press(Key::new(Modifiers::META, KeyCode::Named(NamedKey::Return)));
    assert!(app.prompt_line().is_some());
}

struct Failing {
    reading: FileError,
    writing: FileError,
}

impl FileSystem for Failing {
    fn read(&self, _path: &Path) -> Result<String, FileError> {
        Err(self.reading.clone())
    }

    fn write(&mut self, _path: &Path, _text: &str) -> Result<(), FileError> {
        Err(self.writing.clone())
    }

    fn list(&self, _directory: &Path) -> Result<Vec<Entry>, FileError> {
        Err(self.reading.clone())
    }
}

fn shown(name: &str) -> String {
    PathBuf::from("/q").join(name).display().to_string()
}

fn failing(reading: FileError, writing: FileError) -> App {
    let files = Failing { reading, writing };
    App::with_files(Box::new(files), PathBuf::from("/q"))
}

#[test]
fn names_each_file_problem() {
    let mut app = failing(FileError::NotText, FileError::NotFound);
    find_file(&mut app, "x.R");
    assert_eq!(app.echo(), format!("{} is not UTF-8 text", shown("x.R")));
    let mut app = failing(FileError::Other("disk".to_owned()), FileError::NotFound);
    find_file(&mut app, "x.R");
    assert_eq!(app.echo(), format!("Cannot open {}: disk", shown("x.R")));
    let mut app = failing(FileError::NotFound, FileError::NotFound);
    find_file(&mut app, "x.R");
    typed(&mut app, "y");
    app.press(control('x'));
    app.press(control('s'));
    assert_eq!(
        app.echo(),
        format!("The folder of {} does not exist", shown("x.R"))
    );
    let mut app = failing(FileError::NotFound, FileError::Other("full".to_owned()));
    find_file(&mut app, "x.R");
    typed(&mut app, "y");
    app.press(control('x'));
    app.press(control('s'));
    assert_eq!(app.echo(), format!("Cannot write {}: full", shown("x.R")));
}

#[test]
fn walks_up_to_the_root_and_stays_on_a_visited_file() {
    let mut app = project();
    find_file(&mut app, "a.R");
    find_file(&mut app, "a.R");
    assert_eq!(app.title(), "a.R - radium");
    find_file(&mut app, "../");
    assert!(app.prompt_line().unwrap().ends_with("Find file: /"));
    assert_eq!(app.shown_candidates(), [("p/".to_owned(), true)]);
}

#[test]
fn asks_for_a_file_without_a_folder() {
    let mut app = App::new();
    app.press(control('x'));
    app.press(control('f'));
    assert_eq!(app.prompt_line().unwrap(), "0/0 Find file: ");
}

#[test]
fn names_the_mode_of_each_file() {
    let mut app = project();
    let pairs = [
        ("pixi.toml", "TOML"),
        ("README.md", "Markdown"),
        ("notes.txt", "Text"),
        ("b.R", "R"),
    ];
    for (name, mode) in pairs {
        app.press(control('x'));
        app.press(control('f'));
        typed(&mut app, name);
        app.press(Key::new(Modifiers::META, KeyCode::Named(NamedKey::Return)));
        assert!(app.mode_line().ends_with(mode), "{}", app.mode_line());
        let _element = app.view();
    }
}
