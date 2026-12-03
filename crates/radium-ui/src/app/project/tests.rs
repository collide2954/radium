use std::path::{Path, PathBuf};

use radium_files::FileSystem as _;
use radium_files::memory::MemoryFiles;
use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};

use crate::app::App;

fn workspace(start: &str) -> App {
    let mut files = MemoryFiles::new();
    for (path, text) in [
        ("/work/app/pixi.toml", "[workspace]\n"),
        ("/work/app/R/model.R", "fit <- lm(y ~ x)\n"),
        ("/work/app/R/plot.R", "plot(fit)\n"),
        ("/work/app/.pixi/envs/lib.R", "x\n"),
    ] {
        assert!(files.write(Path::new(path), text).is_ok());
    }
    App::with_files(Box::new(files), PathBuf::from(start))
}

fn project_find_file(app: &mut App) {
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('p')));
    app.press(Key::plain(KeyCode::Char('f')));
}

#[test]
fn visits_a_file_of_the_project() {
    let mut app = workspace("/work/app/R");
    project_find_file(&mut app);
    let root = Path::new("/work/app").display().to_string();
    assert_eq!(
        app.prompt_line(),
        Some(format!("1/3 Find file in {root}: "))
    );
    for letter in "plot".chars() {
        app.press(Key::plain(KeyCode::Char(letter)));
    }
    app.press(Key::plain(KeyCode::Named(NamedKey::Return)));
    assert_eq!(app.text(), "plot(fit)\n");
    assert!(app.mode_line().contains("plot.R"));
}

#[test]
fn uses_the_folder_without_a_project() {
    let mut app = workspace("/elsewhere");
    project_find_file(&mut app);
    let folder = Path::new("/elsewhere").display().to_string();
    assert_eq!(
        app.prompt_line(),
        Some(format!("0/0 Find file in {folder}: "))
    );
}
