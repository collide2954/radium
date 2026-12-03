use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};
use radium_mode::mode::Mode;

use crate::app::App;

fn control_meta(letter: char) -> Key {
    Key::new(
        Modifiers::CONTROL.with(Modifiers::META),
        KeyCode::Char(letter),
    )
}

fn with_line(mode: Mode, line: &str) -> (App, usize) {
    let mut app = App::new();
    app.current.mode = mode;
    app.press(Key::new(Modifiers::META, KeyCode::Char('>')));
    let start = app.text().len();
    assert!(app.current.buffer.insert(line).is_ok());
    (app, start)
}

fn place(app: &mut App, offset: usize) {
    assert!(app.current.buffer.goto(offset));
}

#[test]
fn moves_over_symbols_and_groups() {
    let (mut app, start) = with_line(Mode::R, "x <- f(a, b) + 1");
    place(&mut app, start + 5);
    app.press(control_meta('f'));
    assert_eq!(app.current.buffer.point(), start + 6);
    app.press(control_meta('f'));
    assert_eq!(app.current.buffer.point(), start + 12);
    app.press(control_meta('b'));
    assert_eq!(app.current.buffer.point(), start + 6);
    app.press(control_meta('b'));
    assert_eq!(app.current.buffer.point(), start + 5);
    assert_eq!(app.echo(), "");
}

#[test]
fn stops_at_the_end_of_the_containing_group() {
    let (mut app, start) = with_line(Mode::R, "f(a, b)");
    place(&mut app, start + 6);
    app.press(control_meta('f'));
    assert_eq!(app.current.buffer.point(), start + 6);
    assert_eq!(app.echo(), "Containing expression ends prematurely");
    place(&mut app, start + 2);
    app.press(control_meta('b'));
    assert_eq!(app.current.buffer.point(), start + 2);
    assert_eq!(app.echo(), "Containing expression ends prematurely");
}

#[test]
fn stops_at_an_unbalanced_group() {
    let (mut app, start) = with_line(Mode::R, "g(a, b");
    place(&mut app, start + 1);
    app.press(control_meta('f'));
    assert_eq!(app.current.buffer.point(), start + 1);
    assert_eq!(app.echo(), "Unbalanced parentheses");
}

#[test]
fn moves_over_words_outside_r_code() {
    let (mut app, start) = with_line(Mode::Markdown, "plain words here");
    place(&mut app, start);
    app.press(control_meta('f'));
    assert_eq!(app.current.buffer.point(), start + 5);
    app.press(control_meta('b'));
    assert_eq!(app.current.buffer.point(), start);
}

#[test]
fn moves_inside_an_r_cell_of_markdown() {
    let (mut app, start) = with_line(Mode::Markdown, "```{r}\nh(x)\n```\n");
    place(&mut app, start + 7);
    app.press(control_meta('f'));
    assert_eq!(app.current.buffer.point(), start + 8);
    app.press(control_meta('f'));
    assert_eq!(app.current.buffer.point(), start + 11);
}

fn mark_sexp(app: &mut App) {
    app.press(Key::new(
        Modifiers::CONTROL.with(Modifiers::META),
        KeyCode::Named(NamedKey::Space),
    ));
}

#[test]
fn marks_the_next_expressions() {
    let (mut app, start) = with_line(Mode::R, "x <- f(a) + 1");
    place(&mut app, start + 5);
    mark_sexp(&mut app);
    assert_eq!(app.current.buffer.point(), start + 5);
    assert_eq!(app.current.buffer.mark(), Some(start + 6));
    assert!(app.current.buffer.active());
    mark_sexp(&mut app);
    assert_eq!(app.current.buffer.mark(), Some(start + 9));
    assert_eq!(app.current.buffer.point(), start + 5);
}

#[test]
fn keeps_the_mark_at_an_unbalanced_group() {
    let (mut app, start) = with_line(Mode::R, "f(a");
    place(&mut app, start + 1);
    let before = app.current.buffer.mark();
    mark_sexp(&mut app);
    assert_eq!(app.current.buffer.mark(), before);
    assert_eq!(app.current.buffer.point(), start + 1);
    assert_eq!(app.echo(), "Unbalanced parentheses");
}

#[test]
fn kills_expressions_into_one_entry() {
    let (mut app, start) = with_line(Mode::R, "x <- f(a, b) + 1");
    place(&mut app, start + 5);
    app.press(control_meta('k'));
    app.press(control_meta('k'));
    assert!(app.text().ends_with("\nx <-  + 1"));
    assert_eq!(app.ring.current(), Some("f(a, b)"));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('l')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('k')));
    assert_eq!(app.ring.current(), Some(" + 1"));
    assert_eq!(app.ring.len(), 2);
}

#[test]
fn refuses_to_kill_in_a_directory_buffer() {
    let (mut app, start) = with_line(Mode::R, "f(a)");
    app.current.mode = Mode::Directory;
    place(&mut app, start);
    app.press(control_meta('k'));
    assert!(app.text().ends_with("\nf(a)"));
    assert_eq!(app.echo(), "Buffer is read-only");
}

#[test]
fn moves_up_and_down_the_groups() {
    let (mut app, start) = with_line(Mode::R, "f(a, g(b), c)");
    place(&mut app, start + 11);
    app.press(control_meta('u'));
    assert_eq!(app.current.buffer.point(), start + 1);
    app.press(control_meta('u'));
    assert_eq!(app.current.buffer.point(), start + 1);
    assert_eq!(app.echo(), "Unbalanced parentheses");
    app.press(control_meta('d'));
    assert_eq!(app.current.buffer.point(), start + 2);
    app.press(control_meta('d'));
    assert_eq!(app.current.buffer.point(), start + 7);
    app.press(control_meta('d'));
    assert_eq!(app.current.buffer.point(), start + 7);
    assert_eq!(app.echo(), "Containing expression ends prematurely");
}

#[test]
fn keeps_the_point_for_groups_outside_r_code() {
    let (mut app, start) = with_line(Mode::Markdown, "a (b)");
    place(&mut app, start);
    app.press(control_meta('d'));
    assert_eq!(app.current.buffer.point(), start);
}
