use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};
use radium_mode::mode::Mode;

use crate::app::App;

fn named(key: NamedKey) -> Key {
    Key::plain(KeyCode::Named(key))
}

fn typed(app: &mut App, text: &str) {
    for letter in text.chars() {
        let key = match letter {
            ' ' => named(NamedKey::Space),
            '\n' => named(NamedKey::Return),
            _ => Key::plain(KeyCode::Char(letter)),
        };
        app.press(key);
    }
}

fn at_end() -> App {
    let mut app = App::new();
    app.press(Key::new(Modifiers::META, KeyCode::Char('>')));
    app
}

#[test]
fn indents_new_lines_and_closing_braces() {
    let mut app = at_end();
    typed(&mut app, "f <- function() {\nx\n}");
    assert!(app.text().ends_with("\nf <- function() {\n  x\n}"));
    assert_eq!(app.current.buffer.point(), app.text().len());
}

#[test]
fn indents_the_line_with_tab() {
    let mut app = at_end();
    typed(&mut app, "foo(a,\n");
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('a')));
    typed(&mut app, "  ");
    app.press(named(NamedKey::Tab));
    typed(&mut app, "b");
    assert!(app.text().ends_with("\nfoo(a,\n    b"));
    app.press(named(NamedKey::Tab));
    assert_eq!(app.current.buffer.point(), app.text().len());
}

#[test]
fn moves_tab_stops_outside_r() {
    let mut app = at_end();
    app.current.mode = Mode::Text;
    app.press(named(NamedKey::Tab));
    typed(&mut app, "a");
    app.press(named(NamedKey::Tab));
    typed(&mut app, "{\n");
    assert!(app.text().ends_with("\n  a {\n"));
}

#[test]
fn removes_trailing_blanks_and_skips_strings() {
    let mut app = at_end();
    typed(&mut app, "x  \n\"a\nb");
    assert!(app.text().ends_with("\nx\n\"a\nb"));
}
