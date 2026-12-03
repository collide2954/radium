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

#[test]
fn undoes_a_new_line_and_its_indentation_in_one_step() {
    let mut app = at_end();
    typed(&mut app, "g <- function() {\nx  \n}");
    assert!(app.text().ends_with("\ng <- function() {\n  x\n}"));
    let undo = Key::new(Modifiers::CONTROL, KeyCode::Char('/'));
    app.press(undo);
    assert!(app.text().ends_with("\ng <- function() {\n  x\n  "));
    app.press(undo);
    assert!(app.text().ends_with("\ng <- function() {\n  x  "));
    app.press(undo);
    assert!(app.text().ends_with("\ng <- function() {\n  "));
    app.press(undo);
    assert!(app.text().ends_with("\ng <- function() {"));
}

#[test]
fn leaves_strings_and_indentation_alone() {
    let mut app = at_end();
    typed(&mut app, "\"a\n}\n");
    app.press(named(NamedKey::Tab));
    assert!(app.text().ends_with("\n\"a\n}\n"));
    typed(&mut app, "\"\n  ");
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('a')));
    typed(&mut app, "}");
    assert!(app.text().ends_with("\n\"\n}  "));
}

#[test]
fn indents_r_cells_in_markdown() {
    let mut app = at_end();
    app.current.mode = Mode::Markdown;
    typed(&mut app, "\n```{r}\nf <- function() {\nx\n}\n```\ntext");
    assert!(
        app.text()
            .ends_with("\n```{r}\nf <- function() {\n  x\n}\n```\ntext")
    );
    app.press(named(NamedKey::Tab));
    assert!(app.text().ends_with("\ntext  "));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('p')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('p')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('p')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('a')));
    typed(&mut app, "    ");
    app.press(named(NamedKey::Tab));
    assert!(app.text().contains("\n  x\n}\n```\n"));
}
