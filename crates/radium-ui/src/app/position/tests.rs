use radium_keymap::key::{Key, KeyCode, Modifiers};

use crate::app::App;

fn describe_at(app: &mut App, at: usize) -> String {
    assert!(app.current.buffer.goto(at));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('=')));
    app.echo().to_owned()
}

fn with_text(text: &str) -> App {
    let mut app = App::new();
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('h')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('w')));
    assert!(app.current.buffer.insert(text).is_ok());
    app
}

#[test]
fn describes_the_character_after_the_point() {
    let mut app = with_text("ab é\n");
    assert_eq!(
        describe_at(&mut app, 0),
        "Char: a (97, #o141, #x61) point=1 of 5 (0%) column=0"
    );
    assert_eq!(
        describe_at(&mut app, 2),
        "Char: SPC (32, #o40, #x20) point=3 of 5 (40%) column=2"
    );
    assert_eq!(
        describe_at(&mut app, 3),
        "Char: é (233, #o351, #xe9, file ...) point=4 of 5 (60%) column=3"
    );
    assert_eq!(
        describe_at(&mut app, 5),
        "Char: C-j (10, #o12, #xa) point=5 of 5 (80%) column=4"
    );
    assert_eq!(describe_at(&mut app, 6), "point=6 of 5 (EOB) column=0");
}

#[test]
fn names_control_characters_as_keys() {
    let mut app = with_text("\t\u{1}\r\u{1b}\u{7f}\u{0}");
    assert!(describe_at(&mut app, 0).starts_with("Char: TAB (9,"));
    assert!(describe_at(&mut app, 1).starts_with("Char: C-a (1,"));
    assert!(describe_at(&mut app, 2).starts_with("Char: RET (13,"));
    assert!(describe_at(&mut app, 3).starts_with("Char: ESC (27,"));
    assert!(describe_at(&mut app, 4).starts_with("Char: DEL (127,"));
    assert!(describe_at(&mut app, 5).starts_with("Char: C-@ (0,"));
}

#[test]
fn rounds_the_percent_to_even() {
    let mut app = with_text("abcdefgh");
    assert!(describe_at(&mut app, 1).contains("(12%)"));
    assert!(describe_at(&mut app, 3).contains("(38%)"));
    assert!(describe_at(&mut app, 2).contains("(25%)"));
}

#[test]
fn shows_the_line_of_the_point() {
    let mut app = with_text("a\nb\nc");
    assert!(app.current.buffer.goto(3));
    app.run_other(super::WHAT_LINE);
    assert_eq!(app.echo(), "Line 2");
    assert!(app.current.buffer.goto(5));
    app.run_other(super::WHAT_LINE);
    assert_eq!(app.echo(), "Line 3");
}
