use radium_keymap::key::{Key, KeyCode, Modifiers};
use radium_mode::mode::Mode;

use crate::app::App;

fn after_press(text: &str, point: usize) -> (String, usize) {
    let mut app = App::new();
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('h')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('w')));
    assert!(app.current.buffer.insert(text).is_ok());
    assert!(app.current.buffer.goto(point));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('t')));
    (app.text(), app.current.buffer.point())
}

#[test]
fn swaps_the_line_with_the_line_before() {
    assert_eq!(after_press("a\nbb\nc\n", 3), ("bb\na\nc\n".to_owned(), 5));
}

#[test]
fn swaps_the_first_two_lines_from_the_first_line() {
    assert_eq!(after_press("a\nbb\nc\n", 0), ("bb\na\nc\n".to_owned(), 5));
}

#[test]
fn adds_a_line_feed_to_the_last_line() {
    assert_eq!(after_press("a\nb", 3), ("b\na\n".to_owned(), 4));
    assert_eq!(after_press("a", 0), ("\na\n".to_owned(), 3));
}

#[test]
fn refuses_a_directory_buffer() {
    let mut app = App::new();
    app.current.mode = Mode::Directory;
    let text = app.text();
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('t')));
    assert_eq!(app.text(), text);
    assert_eq!(app.echo(), "Buffer is read-only");
}
