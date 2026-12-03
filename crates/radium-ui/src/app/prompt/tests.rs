use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};

use crate::app::App;

fn meta(letter: char) -> Key {
    Key::new(Modifiers::META, KeyCode::Char(letter))
}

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

#[test]
fn runs_a_command_from_m_x() {
    let mut app = App::new();
    app.press(meta('x'));
    assert_eq!(app.prompt_line(), Some("1/72 M-x ".to_owned()));
    typed(&mut app, "end buf");
    assert_eq!(app.prompt_line(), Some("1/1 M-x end buf".to_owned()));
    assert_eq!(app.shown_candidates(), [("end-of-buffer".to_owned(), true)]);
    app.press(named(NamedKey::Return));
    assert_eq!(app.prompt_line(), None);
    assert_eq!(app.echo(), "");
    assert!(app.mode_line().starts_with("--  *scratch*   (4,0)"));
}

#[test]
fn moves_and_edits_inside_the_minibuffer() {
    let mut app = App::new();
    app.press(meta('x'));
    typed(&mut app, "kill");
    assert_eq!(
        app.shown_candidates(),
        [
            ("kill-region".to_owned(), true),
            ("kill-line".to_owned(), false),
            ("kill-ring-save".to_owned(), false),
            ("kill-word".to_owned(), false),
            ("backward-kill-word".to_owned(), false),
            ("kill-buffer".to_owned(), false),
            ("kill-sexp".to_owned(), false),
            ("kill-whole-line".to_owned(), false)
        ]
    );
    app.press(control('n'));
    assert_eq!(app.prompt_line(), Some("2/8 M-x kill".to_owned()));
    app.press(named(NamedKey::Up));
    app.press(named(NamedKey::Down));
    app.press(control('p'));
    assert_eq!(app.prompt_line(), Some("1/8 M-x kill".to_owned()));
    app.press(named(NamedKey::Backspace));
    assert_eq!(app.prompt_line(), Some("1/8 M-x kil".to_owned()));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('z')));
    assert_eq!(app.prompt_line(), Some("1/8 M-x kil".to_owned()));
}

#[test]
fn quits_and_keeps_open_without_a_match() {
    let mut app = App::new();
    app.press(meta('x'));
    typed(&mut app, "zz");
    assert_eq!(app.prompt_line(), Some("0/0 M-x zz".to_owned()));
    app.press(named(NamedKey::Return));
    assert!(app.prompt_line().is_some());
    app.press(control('g'));
    assert_eq!(app.prompt_line(), None);
    assert_eq!(app.echo(), "Quit");
    app.press(meta('x'));
    app.press(named(NamedKey::Escape));
    assert_eq!(app.prompt_line(), None);
}

#[test]
fn shows_ten_candidates_around_the_selection() {
    let mut app = App::new();
    app.press(meta('x'));
    assert_eq!(app.shown_candidates().len(), 10);
    for _ in 0..12 {
        app.press(control('n'));
    }
    let shown = app.shown_candidates();
    assert_eq!(shown.len(), 10);
    assert_eq!(shown.last().map(|(_, selected)| *selected), Some(true));
    let _element = app.view();
}

#[test]
fn runs_a_command_that_the_minibuffer_refuses() {
    let mut app = App::new();
    app.press(meta('x'));
    typed(&mut app, "backward-char");
    app.press(named(NamedKey::Return));
    assert_eq!(app.echo(), "Beginning of buffer");
    assert_eq!(app.shown_candidates(), []);
}

#[test]
fn runs_the_file_and_window_commands_from_m_x() {
    let mut app = App::new();
    app.press(meta('x'));
    assert_eq!(app.prompt_line(), Some("1/72 M-x ".to_owned()));
    typed(&mut app, "save-buffer");
    app.press(named(NamedKey::Return));
    assert_eq!(app.echo(), "Buffer *scratch* has no file");
    app.press(meta('x'));
    typed(&mut app, "find-file");
    app.press(named(NamedKey::Return));
    assert_eq!(app.prompt_line(), Some("0/0 Find file: ".to_owned()));
}
