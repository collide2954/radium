use radium_keymap::key::{Key, KeyCode, Modifiers};
use radium_mode::mode::Mode;

use crate::app::App;

fn with_text(text: &str) -> (App, usize) {
    let mut app = App::new();
    app.press(Key::new(Modifiers::META, KeyCode::Char('>')));
    let start = app.text().len();
    assert!(app.current.buffer.insert(text).is_ok());
    assert!(app.current.buffer.goto(start));
    (app, start)
}

fn zap(app: &mut App, letter: char) {
    app.press(Key::new(Modifiers::META, KeyCode::Char('z')));
    assert_eq!(app.echo(), "Zap to char: ");
    app.press(Key::plain(KeyCode::Char(letter)));
}

#[test]
fn kills_through_the_next_character() {
    let (mut app, _) = with_text("x <- f(a, b)");
    zap(&mut app, '(');
    assert!(app.text().ends_with("\na, b)"));
    assert_eq!(app.ring.current(), Some("x <- f("));
    assert_eq!(app.echo(), "");
}

#[test]
fn matches_case_only_for_a_capital_letter() {
    let (mut app, start) = with_text("abcB");
    zap(&mut app, 'B');
    assert!(app.text().ends_with('\n'));
    assert!(app.current.buffer.undo());
    assert!(app.current.buffer.goto(start));
    zap(&mut app, 'b');
    assert!(app.text().ends_with("\ncB"));
}

#[test]
fn joins_the_kill_before_it() {
    let (mut app, _) = with_text("ab\ncd");
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('k')));
    zap(&mut app, 'c');
    assert_eq!(app.ring.current(), Some("ab\nc"));
    assert_eq!(app.ring.len(), 1);
}

#[test]
fn reports_a_missing_character_and_a_quit() {
    let (mut app, _) = with_text("ab");
    zap(&mut app, 'q');
    assert_eq!(app.echo(), "Search failed: \"q\"");
    assert!(app.text().ends_with("\nab"));
    app.press(Key::new(Modifiers::META, KeyCode::Char('z')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('g')));
    assert_eq!(app.echo(), "Quit");
    app.press(Key::plain(KeyCode::Char('z')));
    assert!(app.text().ends_with("\nzab"));
}

#[test]
fn refuses_a_directory_buffer() {
    let (mut app, _) = with_text("ab");
    app.current.mode = Mode::Directory;
    app.press(Key::new(Modifiers::META, KeyCode::Char('z')));
    assert_eq!(app.echo(), "Buffer is read-only");
}
