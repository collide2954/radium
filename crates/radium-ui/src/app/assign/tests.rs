use radium_keymap::key::{Key, KeyCode, Modifiers};
use radium_mode::mode::Mode;

use crate::app::App;

fn with_text(mode: Mode, text: &str) -> (App, usize) {
    let mut app = App::new();
    app.current.mode = mode;
    app.press(Key::new(Modifiers::META, KeyCode::Char('>')));
    let start = app.text().len();
    assert!(app.current.buffer.insert(text).is_ok());
    (app, start)
}

fn insert_assign(app: &mut App) {
    app.press(Key::new(Modifiers::META, KeyCode::Char('-')));
}

#[test]
fn inserts_the_assignment_between_blanks() {
    let (mut app, start) = with_text(Mode::R, "x  ");
    insert_assign(&mut app);
    assert!(app.text().ends_with("\nx <- "));
    assert_eq!(app.current.buffer.point(), start + 5);
    assert!(app.current.buffer.undo());
    assert!(app.text().ends_with("\nx  "));
}

#[test]
fn turns_a_second_press_into_a_minus() {
    let (mut app, start) = with_text(Mode::R, "x");
    insert_assign(&mut app);
    insert_assign(&mut app);
    assert!(app.text().ends_with("\nx-"));
    assert_eq!(app.current.buffer.point(), start + 2);
}

#[test]
fn inserts_a_minus_in_strings_comments_and_prose() {
    let (mut app, start) = with_text(Mode::R, "\"a b\" # c");
    assert!(app.current.buffer.goto(start + 2));
    insert_assign(&mut app);
    assert!(app.text().ends_with("\n\"a- b\" # c"));
    assert!(app.current.buffer.goto(app.text().len()));
    insert_assign(&mut app);
    assert!(app.text().ends_with("\n\"a- b\" # c-"));
    let (mut prose, _) = with_text(Mode::Markdown, "a");
    insert_assign(&mut prose);
    assert!(prose.text().ends_with("\na-"));
}

#[test]
fn refuses_a_directory_buffer() {
    let (mut app, _) = with_text(Mode::R, "x");
    app.current.mode = Mode::Directory;
    insert_assign(&mut app);
    assert!(app.text().ends_with("\nx"));
    assert_eq!(app.echo(), "Buffer is read-only");
}

fn insert_pipe(app: &mut App) {
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('M')));
}

#[test]
fn inserts_and_removes_the_pipe() {
    let (mut app, start) = with_text(Mode::R, "x ");
    insert_pipe(&mut app);
    assert!(app.text().ends_with("\nx |> "));
    assert_eq!(app.current.buffer.point(), start + 5);
    insert_pipe(&mut app);
    assert!(app.text().ends_with("\nx"));
    assert_eq!(app.current.buffer.point(), start + 1);
}

#[test]
fn keeps_strings_comments_and_prose_for_the_pipe() {
    let (mut app, start) = with_text(Mode::R, "# a");
    insert_pipe(&mut app);
    assert!(app.text().ends_with("\n# a"));
    assert_eq!(app.current.buffer.point(), start + 3);
}
