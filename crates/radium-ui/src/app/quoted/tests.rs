use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};
use radium_mode::mode::Mode;

use crate::app::App;

fn quoted(key: Key) -> (String, String) {
    let mut app = App::new();
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('h')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('w')));
    assert!(app.current.buffer.insert("x").is_ok());
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('q')));
    let prompt = app.echo().to_owned();
    app.press(key);
    (prompt, app.text())
}

#[test]
fn inserts_the_next_key_as_a_character() {
    let tab = Key::plain(KeyCode::Named(NamedKey::Tab));
    assert_eq!(quoted(tab), ("C-q-".to_owned(), "x\t".to_owned()));
    assert_eq!(quoted(Key::plain(KeyCode::Char('é'))).1, "xé");
    assert_eq!(
        quoted(Key::plain(KeyCode::Named(NamedKey::Return))).1,
        "x\r"
    );
    assert_eq!(quoted(Key::plain(KeyCode::Named(NamedKey::Space))).1, "x ");
    assert_eq!(
        quoted(Key::plain(KeyCode::Named(NamedKey::Backspace))).1,
        "x\u{7f}"
    );
    assert_eq!(
        quoted(Key::plain(KeyCode::Named(NamedKey::Escape))).1,
        "x\u{1b}"
    );
}

#[test]
fn inserts_control_characters() {
    let control = |letter: char| Key::new(Modifiers::CONTROL, KeyCode::Char(letter));
    assert_eq!(quoted(control('j')).1, "x\n");
    assert_eq!(quoted(control('l')).1, "x\u{c}");
    assert_eq!(quoted(control('@')).1, "x\u{0}");
}

#[test]
fn quits_on_other_keys() {
    let (_, text) = quoted(Key::new(Modifiers::META, KeyCode::Char('a')));
    assert_eq!(text, "x");
    let mut app = App::new();
    app.current.mode = Mode::Directory;
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('q')));
    assert_eq!(app.echo(), "Buffer is read-only");
}
