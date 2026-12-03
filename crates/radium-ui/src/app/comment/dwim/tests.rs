use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};
use radium_mode::mode::Mode;

use super::aligned;
use crate::app::App;

fn with_text(mode: Mode, text: &str) -> (App, usize) {
    let mut app = App::new();
    app.current.mode = mode;
    app.press(Key::new(Modifiers::META, KeyCode::Char('>')));
    let start = app.text().len();
    assert!(app.current.buffer.insert(text).is_ok());
    (app, start)
}

fn comment_dwim(app: &mut App, offset: usize) {
    assert!(app.current.buffer.goto(offset));
    app.press(Key::new(Modifiers::META, KeyCode::Char(';')));
}

#[test]
fn aligns_a_comment_at_the_comment_column() {
    assert_eq!(
        aligned("x <- 1", "# "),
        format!("x <- 1{}# ", " ".repeat(26))
    );
    let long = "y".repeat(40);
    assert_eq!(aligned(&long, "# a"), format!("{long} # a"));
}

#[test]
fn adds_a_comment_after_code() {
    let (mut app, start) = with_text(Mode::R, "x <- 1  ");
    comment_dwim(&mut app, start);
    let line = format!("x <- 1{}# ", " ".repeat(26));
    assert!(app.text().ends_with(&format!("\n{line}")));
    assert_eq!(app.current.buffer.point(), start + line.len());
}

#[test]
fn moves_an_existing_comment_and_goes_into_it() {
    let (mut app, start) = with_text(Mode::R, "x <- 1 #  note\n");
    comment_dwim(&mut app, start);
    let code = format!("x <- 1{}", " ".repeat(26));
    assert!(app.text().ends_with(&format!("\n{code}#  note\n")));
    assert_eq!(app.current.buffer.point(), start + code.len() + 3);
}

#[test]
fn ignores_a_hash_in_a_string() {
    let (mut app, start) = with_text(Mode::R, "paste(\"#\", y)");
    comment_dwim(&mut app, start);
    let line = format!("paste(\"#\", y){}# ", " ".repeat(19));
    assert!(app.text().ends_with(&format!("\n{line}")));
}

#[test]
fn indents_a_comment_on_a_blank_line() {
    let (mut app, start) = with_text(Mode::R, "f <- function() {\n\n}");
    comment_dwim(&mut app, start + 18);
    assert!(app.text().ends_with("\nf <- function() {\n  # \n}"));
    assert_eq!(app.current.buffer.point(), start + 22);
}

#[test]
fn indents_a_comment_line_and_goes_into_it() {
    let (mut app, start) = with_text(Mode::R, "f <- function() {\n#  a\n}");
    comment_dwim(&mut app, start + 20);
    assert!(app.text().ends_with("\nf <- function() {\n  #  a\n}"));
    assert_eq!(app.current.buffer.point(), start + 23);
}

#[test]
fn keeps_the_blanks_outside_r_code() {
    let (mut app, start) = with_text(Mode::Markdown, "   ");
    comment_dwim(&mut app, start + 1);
    assert!(app.text().ends_with("\n   # "));
    assert_eq!(app.current.buffer.point(), start + 5);
}

#[test]
fn toggles_the_lines_of_an_active_region() {
    let (mut app, start) = with_text(Mode::R, "a\nb");
    assert!(app.current.buffer.goto(start));
    app.press(Key::new(
        Modifiers::CONTROL,
        KeyCode::Named(NamedKey::Space),
    ));
    comment_dwim(&mut app, start + 3);
    assert!(app.text().ends_with("\n# a\n# b"));
}

#[test]
fn refuses_a_directory_buffer() {
    let (mut app, start) = with_text(Mode::R, "a");
    app.current.mode = Mode::Directory;
    comment_dwim(&mut app, start);
    assert_eq!(app.echo(), "Buffer is read-only");
}
