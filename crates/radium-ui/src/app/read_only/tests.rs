use radium_keymap::key::{Key, KeyCode, Modifiers};

use crate::app::App;

fn toggle(app: &mut App) {
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('q')));
}

#[test]
fn toggles_the_read_only_state() {
    let mut app = App::new();
    let text = app.text();
    toggle(&mut app);
    assert_eq!(app.echo(), "Read-Only mode enabled in current buffer");
    assert!(app.mode_line().starts_with("%%"), "{}", app.mode_line());
    app.press(Key::plain(KeyCode::Char('a')));
    assert_eq!(app.echo(), "Buffer is read-only");
    app.press(Key::new(Modifiers::META, KeyCode::Char(';')));
    assert_eq!(app.echo(), "Buffer is read-only");
    assert_eq!(app.text(), text);
    toggle(&mut app);
    assert_eq!(app.echo(), "Read-Only mode disabled in current buffer");
    app.press(Key::plain(KeyCode::Char('a')));
    assert_eq!(app.text(), format!("a{text}"));
    toggle(&mut app);
    assert!(app.mode_line().starts_with("%*"), "{}", app.mode_line());
}

#[test]
fn keeps_a_directory_read_only() {
    let mut app = App::new();
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('d')));
    app.press(Key::plain(KeyCode::Named(
        radium_keymap::key::NamedKey::Return,
    )));
    toggle(&mut app);
    assert_eq!(app.echo(), "Buffer is read-only");
    assert!(app.mode_line().starts_with("%%"), "{}", app.mode_line());
    app.press(Key::new(Modifiers::META, KeyCode::Char('q')));
    assert_eq!(app.echo(), "Buffer is read-only");
}
