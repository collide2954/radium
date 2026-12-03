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
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('o')));
    (app.text(), app.current.buffer.point())
}

#[test]
fn leaves_one_of_many_blank_lines() {
    assert_eq!(after_press("a\n\n\n\nb", 3), ("a\n\nb".to_owned(), 2));
    assert_eq!(after_press("a\n \t\n  \nb", 2), ("a\n \t\nb".to_owned(), 2));
}

#[test]
fn deletes_an_isolated_blank_line() {
    assert_eq!(after_press("a\n\nb", 2), ("a\nb".to_owned(), 2));
    assert_eq!(after_press("\nb", 0), ("b".to_owned(), 0));
}

#[test]
fn deletes_the_blank_lines_after_a_line_with_text() {
    assert_eq!(after_press("a\n\n\nb", 1), ("a\nb".to_owned(), 1));
    assert_eq!(after_press("a\nb", 0), ("a\nb".to_owned(), 0));
    assert_eq!(after_press("a\n\n\n", 0), ("a\n".to_owned(), 0));
}

#[test]
fn deletes_a_blank_last_line() {
    assert_eq!(after_press("a\n  \n", 2), ("a\n".to_owned(), 2));
}

#[test]
fn refuses_a_directory_buffer() {
    let mut app = App::new();
    app.current.mode = Mode::Directory;
    let text = app.text();
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('o')));
    assert_eq!(app.text(), text);
    assert_eq!(app.echo(), "Buffer is read-only");
}
