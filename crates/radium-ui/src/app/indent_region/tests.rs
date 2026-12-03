use radium_keymap::key::{Key, KeyCode, Modifiers};
use radium_mode::mode::Mode;

use crate::app::App;

const MESSY: &str = "f <- function(x) {\nx + 1\n      y\n}\n";

fn with_text(text: &str) -> App {
    let mut app = App::new();
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('h')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('w')));
    assert!(app.current.buffer.insert(text).is_ok());
    app
}

fn indent_region(app: &mut App) {
    let both = Modifiers {
        control: true,
        meta: true,
        ..Modifiers::NONE
    };
    app.press(Key::new(both, KeyCode::Char('\\')));
}

#[test]
fn indents_each_line_of_the_region() {
    let mut app = with_text(MESSY);
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('h')));
    indent_region(&mut app);
    assert_eq!(app.text(), "f <- function(x) {\n  x + 1\n  y\n}\n");
    assert_eq!(app.current.buffer.point(), 0);
    assert_eq!(app.current.buffer.mark(), Some(app.text().len()));
    assert!(!app.current.buffer.active());
}

#[test]
fn keeps_the_lines_outside_the_region() {
    let mut app = with_text(MESSY);
    let second = MESSY.find("x + 1").unwrap_or(0);
    assert!(app.current.buffer.goto(second + 2));
    app.current.buffer.set_mark();
    assert!(app.current.buffer.goto(second + 3));
    indent_region(&mut app);
    assert_eq!(app.text(), "f <- function(x) {\n  x + 1\n      y\n}\n");
    assert_eq!(app.current.buffer.point(), second + 5);
}

#[test]
fn needs_a_mark() {
    let mut app = App::new();
    indent_region(&mut app);
    assert_eq!(app.echo(), "The mark is not set now, so there is no region");
}

#[test]
fn keeps_text_outside_r_code() {
    let mut app = with_text("a\n    b\n");
    app.current.mode = Mode::Text;
    app.current.buffer.set_mark();
    assert!(app.current.buffer.goto(0));
    indent_region(&mut app);
    assert_eq!(app.text(), "a\n    b\n");
}
