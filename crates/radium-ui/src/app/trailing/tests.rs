use radium_keymap::key::{Key, KeyCode, Modifiers};
use radium_mode::mode::Mode;

use super::DELETE_TRAILING_WHITESPACE;
use crate::app::App;

fn with_text(text: &str, point: usize) -> App {
    let mut app = App::new();
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('h')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('w')));
    assert!(app.current.buffer.insert(text).is_ok());
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('g')));
    assert!(app.current.buffer.goto(point));
    app
}

#[test]
fn deletes_trailing_blanks_and_lines_of_the_buffer() {
    let text = "a  \nb\t\n  \nc \n\n\n";
    let mut app = with_text(text, text.len());
    app.run_other(DELETE_TRAILING_WHITESPACE);
    assert_eq!(app.text(), "a\nb\n\nc\n");
    assert_eq!(app.current.buffer.point(), "a\nb\n\nc\n".len());
    assert!(app.current.buffer.undo());
    assert_eq!(app.text(), text);
}

#[test]
fn moves_the_point_with_the_text() {
    let mut app = with_text("x  \ny", 2);
    app.run_other(DELETE_TRAILING_WHITESPACE);
    assert_eq!(app.text(), "x\ny");
    assert_eq!(app.current.buffer.point(), 1);
    let mut clean = with_text("x\ny", 3);
    clean.run_other(DELETE_TRAILING_WHITESPACE);
    assert_eq!(clean.text(), "x\ny");
    assert_eq!(clean.current.buffer.point(), 3);
}

#[test]
fn keeps_to_the_active_region() {
    let mut app = with_text("a  \nb  \nc  \n\n", 0);
    app.current.buffer.set_mark();
    assert!(app.current.buffer.goto(6));
    app.run_other(DELETE_TRAILING_WHITESPACE);
    assert_eq!(app.text(), "a\nb  \nc  \n\n");
}

#[test]
fn refuses_a_directory_buffer() {
    let mut app = with_text("a  \n", 0);
    app.current.mode = Mode::Directory;
    app.run_other(DELETE_TRAILING_WHITESPACE);
    assert_eq!(app.text(), "a  \n");
    assert_eq!(app.echo(), "Buffer is read-only");
}
