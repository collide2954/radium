use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};

use crate::app::App;

fn meta(letter: char) -> Key {
    Key::new(Modifiers::META, KeyCode::Char(letter))
}

fn control(letter: char) -> Key {
    Key::new(Modifiers::CONTROL, KeyCode::Char(letter))
}

fn enter(app: &mut App, keys: &[Key], input: &str) {
    for key in keys {
        app.press(*key);
    }
    for letter in input.chars() {
        app.press(Key::plain(KeyCode::Char(letter)));
    }
    app.press(Key::plain(KeyCode::Named(NamedKey::Return)));
}

#[test]
fn goes_to_the_start_of_a_line() {
    let mut app = App::new();
    app.press(meta('g'));
    app.press(Key::plain(KeyCode::Char('g')));
    assert_eq!(app.prompt_line(), Some("Goto line: ".to_owned()));
    enter(&mut app, &[], "2");
    let second = app.text().find('\n').unwrap_or(0) + 1;
    assert_eq!(app.current.buffer.point(), second);
    assert_eq!(app.echo(), "Mark set");
    assert_eq!(app.current.buffer.mark(), Some(0));
    assert!(!app.current.buffer.active());
    enter(&mut app, &[meta('g'), meta('g')], "99");
    assert_eq!(app.current.buffer.point(), app.text().len());
    enter(&mut app, &[meta('g'), meta('g')], "-4");
    assert_eq!(app.current.buffer.point(), 0);
}

#[test]
fn waits_for_a_number() {
    let mut app = App::new();
    enter(&mut app, &[meta('g'), meta('g')], "two");
    assert_eq!(app.prompt_line(), Some("Goto line: two".to_owned()));
    app.press(control('g'));
    assert_eq!(app.prompt_line(), None);
}

#[test]
fn keeps_an_active_region() {
    let mut app = App::new();
    app.press(Key::new(
        Modifiers::CONTROL,
        KeyCode::Named(NamedKey::Space),
    ));
    enter(&mut app, &[meta('x')], "goto-line");
    enter(&mut app, &[], "3");
    assert_eq!(app.echo(), "");
    assert!(app.current.buffer.active());
    assert_eq!(app.current.buffer.mark(), Some(0));
}

#[test]
fn goes_to_a_character_position() {
    let mut app = App::new();
    app.press(control('x'));
    app.press(Key::plain(KeyCode::Char('h')));
    app.press(control('w'));
    assert!(app.current.buffer.insert("éab").is_ok());
    app.press(meta('g'));
    app.press(Key::plain(KeyCode::Char('c')));
    assert_eq!(app.prompt_line(), Some("Go to char: ".to_owned()));
    enter(&mut app, &[], "2");
    assert_eq!(app.current.buffer.point(), 2);
    enter(&mut app, &[meta('g'), Key::plain(KeyCode::Char('c'))], "99");
    assert_eq!(app.current.buffer.point(), 4);
    enter(&mut app, &[meta('g'), Key::plain(KeyCode::Char('c'))], "0");
    assert_eq!(app.current.buffer.point(), 0);
}

#[test]
fn keeps_asking_for_a_character_number() {
    let mut app = App::new();
    enter(&mut app, &[meta('g'), Key::plain(KeyCode::Char('c'))], "x");
    assert_eq!(app.prompt_line(), Some("Go to char: x".to_owned()));
}
