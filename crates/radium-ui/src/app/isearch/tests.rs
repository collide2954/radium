use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};

use crate::app::App;

fn control(letter: char) -> Key {
    Key::new(Modifiers::CONTROL, KeyCode::Char(letter))
}

fn named(key: NamedKey) -> Key {
    Key::plain(KeyCode::Named(key))
}

fn typed(app: &mut App, text: &str) {
    for letter in text.chars() {
        let key = if letter == ' ' {
            named(NamedKey::Space)
        } else {
            Key::plain(KeyCode::Char(letter))
        };
        app.press(key);
    }
}

fn end_of(app: &App, part: &str) -> usize {
    app.text().find(part).unwrap_or(0) + part.len()
}

#[test]
fn moves_to_each_match_as_the_user_types() {
    let mut app = App::new();
    app.press(control('s'));
    assert_eq!(app.search_line(), Some("I-search: ".to_owned()));
    typed(&mut app, "open a");
    assert_eq!(app.search_line(), Some("I-search: open a".to_owned()));
    assert_eq!(app.current.buffer.point(), end_of(&app, "open a"));
    app.press(named(NamedKey::Return));
    assert_eq!(app.search_line(), None);
    assert_eq!(app.echo(), "Mark saved where search started");
    assert_eq!(app.current.buffer.mark(), Some(0));
    assert_eq!(app.current.buffer.point(), end_of(&app, "open a"));
}

#[test]
fn fails_wraps_and_turns_around() {
    let mut app = App::new();
    app.press(control('s'));
    typed(&mut app, "file");
    let after = end_of(&app, "a file");
    app.press(control('s'));
    assert_eq!(app.search_line(), Some("Failing I-search: file".to_owned()));
    app.press(control('s'));
    assert_eq!(app.search_line(), Some("Wrapped I-search: file".to_owned()));
    assert_eq!(app.current.buffer.point(), after);
    typed(&mut app, "x");
    assert_eq!(
        app.search_line(),
        Some("Failing wrapped I-search: filex".to_owned())
    );
    app.press(named(NamedKey::Backspace));
    app.press(control('r'));
    assert_eq!(
        app.search_line(),
        Some("Wrapped I-search backward: file".to_owned())
    );
    assert_eq!(app.current.buffer.point(), after - 4);
}

#[test]
fn quits_in_two_steps_from_a_failing_search() {
    let mut app = App::new();
    app.press(control('s'));
    typed(&mut app, "Typo");
    assert_eq!(app.search_line(), Some("Failing I-search: Typo".to_owned()));
    app.press(control('g'));
    assert_eq!(app.search_line(), Some("I-search: Typ".to_owned()));
    app.press(control('g'));
    assert_eq!(app.search_line(), None);
    assert_eq!(app.echo(), "Quit");
    assert_eq!(app.current.buffer.point(), 0);
}

#[test]
fn searches_backward_and_repeats_the_last_string() {
    let mut app = App::new();
    app.press(Key::new(Modifiers::META, KeyCode::Char('>')));
    app.press(control('r'));
    typed(&mut app, "is");
    assert_eq!(
        app.current.buffer.point(),
        app.text().rfind("is").unwrap_or(0)
    );
    app.press(named(NamedKey::Return));
    app.press(Key::new(Modifiers::META, KeyCode::Char('<')));
    app.press(control('s'));
    app.press(control('s'));
    assert_eq!(app.search_line(), Some("I-search: is".to_owned()));
    assert_eq!(app.current.buffer.point(), end_of(&app, "is"));
    let first = app.text().find("is").unwrap_or(0);
    let lazy = app.lazy_matches();
    assert_eq!(lazy.len(), 3);
    assert_eq!(lazy.first(), Some(&(first, first + 2)));
    let _element = app.view();
}

#[test]
fn ends_the_search_and_runs_another_key() {
    let mut app = App::new();
    app.press(control('s'));
    typed(&mut app, "Type");
    app.press(control('a'));
    assert_eq!(app.search_line(), None);
    assert_eq!(
        app.current.buffer.point(),
        app.text().find("# Type").unwrap_or(0)
    );
    assert_eq!(app.current.buffer.mark(), Some(0));
}

#[test]
fn starts_from_m_x_and_turns_around_without_a_string() {
    let mut app = App::new();
    app.press(Key::new(Modifiers::META, KeyCode::Char('x')));
    typed(&mut app, "isearch-backward");
    app.press(named(NamedKey::Return));
    assert_eq!(app.search_line(), Some("I-search backward: ".to_owned()));
    app.press(control('s'));
    assert_eq!(app.search_line(), Some("I-search: ".to_owned()));
    app.press(named(NamedKey::Backspace));
    app.press(named(NamedKey::Backspace));
    app.press(named(NamedKey::Return));
    assert_eq!(app.echo(), "");
}

#[test]
fn keeps_an_active_region_and_shows_it() {
    let mut app = App::new();
    app.press(Key::new(
        Modifiers::CONTROL,
        KeyCode::Named(NamedKey::Space),
    ));
    app.press(control('s'));
    typed(&mut app, "Type");
    app.press(named(NamedKey::Return));
    assert_eq!(app.echo(), "");
    assert!(app.current.buffer.active());
    assert_eq!(app.current.buffer.mark(), Some(0));
    {
        let _element = app.view();
    }
    app.press(control('g'));
    assert!(!app.current.buffer.active());
}
