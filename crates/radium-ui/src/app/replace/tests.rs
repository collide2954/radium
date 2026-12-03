use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};
use radium_mode::mode::Mode;

use crate::app::App;

fn plain(letter: char) -> Key {
    Key::plain(KeyCode::Char(letter))
}

fn named(key: NamedKey) -> Key {
    Key::plain(KeyCode::Named(key))
}

fn typed(app: &mut App, text: &str) {
    for letter in text.chars() {
        app.press(if letter == ' ' {
            named(NamedKey::Space)
        } else {
            plain(letter)
        });
    }
}

fn query_replace(app: &mut App, from: &str, to: &str) {
    app.press(Key::new(Modifiers::META, KeyCode::Char('%')));
    typed(app, from);
    app.press(named(NamedKey::Return));
    typed(app, to);
    app.press(named(NamedKey::Return));
}

#[test]
fn asks_at_each_match() {
    let mut app = App::new();
    app.press(Key::new(Modifiers::META, KeyCode::Char('%')));
    assert_eq!(app.prompt_line(), Some("Query replace: ".to_owned()));
    typed(&mut app, "is");
    app.press(named(NamedKey::Return));
    assert_eq!(
        app.prompt_line(),
        Some("Query replace is with: ".to_owned())
    );
    typed(&mut app, "IS");
    app.press(named(NamedKey::Return));
    assert_eq!(app.echo(), "Query replacing is with IS: (? for help) ");
    assert_eq!(app.current.buffer.point(), 6);
    assert_eq!(app.replace.as_ref().map(super::Replace::span), Some((4, 6)));
    app.press(plain('n'));
    app.press(plain('y'));
    app.press(plain('q'));
    assert_eq!(app.echo(), "Replaced 1 occurrence");
    assert!(
        app.text()
            .starts_with("# This buffer IS for R code that is not saved.")
    );
}

#[test]
fn replaces_all_the_rest_with_a_bang() {
    let mut app = App::new();
    query_replace(&mut app, "is", "");
    app.press(plain('!'));
    assert_eq!(app.echo(), "Replaced 3 occurrences");
    assert!(
        app.text()
            .starts_with("# Th buffer  for R code that  not saved.")
    );
}

#[test]
fn ends_with_a_dot_a_quit_or_another_key() {
    let mut app = App::new();
    query_replace(&mut app, "is", "was");
    app.press(plain('.'));
    assert_eq!(app.echo(), "Replaced 1 occurrence");
    assert!(app.text().starts_with("# Thwas buffer is"));
    query_replace(&mut app, "is", "x");
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('e')));
    assert_eq!(app.echo(), "");
    assert_eq!(
        app.current.buffer.point(),
        app.text().find('\n').unwrap_or(0)
    );
    query_replace(&mut app, "zzz", "x");
    assert_eq!(app.echo(), "Replaced 0 occurrences");
    app.press(Key::new(Modifiers::META, KeyCode::Char('<')));
    query_replace(&mut app, "is", "x");
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('g')));
    assert_eq!(app.echo(), "Replaced 0 occurrences");
}

#[test]
fn refuses_a_read_only_buffer() {
    let mut app = App::new();
    app.current.mode = Mode::Directory;
    app.press(Key::new(Modifiers::META, KeyCode::Char('%')));
    assert_eq!(app.echo(), "Buffer is read-only");
    assert_eq!(app.prompt_line(), None);
}

#[test]
fn copies_the_case_of_each_match() {
    let mut app = App::new();
    app.press(Key::new(Modifiers::META, KeyCode::Char('>')));
    assert!(app.current.buffer.insert("Cat cat CAT").is_ok());
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('a')));
    query_replace(&mut app, "cat", "dog");
    app.press(plain('!'));
    assert!(app.text().ends_with("\nDog dog DOG"));
    assert_eq!(app.current.buffer.point(), app.text().len());
}

#[test]
fn keeps_the_case_when_the_string_has_capitals() {
    let mut app = App::new();
    app.press(Key::new(Modifiers::META, KeyCode::Char('>')));
    assert!(app.current.buffer.insert("Cat cat").is_ok());
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('a')));
    query_replace(&mut app, "Cat", "dog");
    app.press(plain('!'));
    assert!(app.text().ends_with("\ndog cat"));
}
