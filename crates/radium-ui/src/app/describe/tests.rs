use radium_keymap::key::{Key, KeyCode, Modifiers};

use crate::app::App;

fn control(letter: char) -> Key {
    Key::new(Modifiers::CONTROL, KeyCode::Char(letter))
}

fn plain(letter: char) -> Key {
    Key::plain(KeyCode::Char(letter))
}

#[test]
fn names_the_command_of_a_key() {
    let mut app = App::new();
    let text = app.text();
    app.press(control('h'));
    app.press(plain('c'));
    assert_eq!(app.echo(), "Describe the following key: ");
    app.press(control('f'));
    assert_eq!(app.echo(), "C-f runs the command forward-char");
    assert_eq!(app.text(), text);
    assert_eq!(app.current.buffer.point(), 0);
}

#[test]
fn reads_a_sequence_of_keys() {
    let mut app = App::new();
    app.press(control('h'));
    app.press(plain('k'));
    app.press(control('x'));
    assert_eq!(app.echo(), "Describe the following key: C-x-");
    app.press(control('f'));
    assert_eq!(app.echo(), "C-x C-f runs the command find-file");
}

#[test]
fn names_typed_and_undefined_keys() {
    let mut app = App::new();
    let text = app.text();
    app.press(control('h'));
    app.press(plain('c'));
    app.press(plain('a'));
    assert_eq!(app.echo(), "a runs the command self-insert-command");
    app.press(control('h'));
    app.press(plain('c'));
    app.press(control('c'));
    assert_eq!(app.echo(), "C-c is undefined");
    assert_eq!(app.text(), text);
}
