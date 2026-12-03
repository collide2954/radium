use radium_keymap::key::{Key, KeyCode, Modifiers};

use crate::app::App;

fn with_region(text: &str, mark: usize, point: usize) -> App {
    let mut app = App::new();
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('h')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('w')));
    let _inserted = app.current.buffer.insert(text);
    app.dispatcher.forget();
    let _at_mark = app.current.buffer.goto(mark);
    app.current.buffer.set_mark();
    let _at_point = app.current.buffer.goto(point);
    app
}

#[test]
fn deletes_later_copies_of_lines_in_the_region() {
    let mut app = with_region("a\nb\na\nc\nb\n", 0, 10);
    app.run_other(super::DELETE_DUPLICATE_LINES);
    assert_eq!(app.text(), "a\nb\nc\n");
    assert_eq!(app.echo(), "Deleted 2 duplicate lines");
    assert_eq!(app.current.buffer.point(), 6);
}

#[test]
fn deletes_a_last_line_without_a_line_feed() {
    let mut app = with_region("x\nx\ny\nx", 0, 7);
    app.run_other(super::DELETE_DUPLICATE_LINES);
    assert_eq!(app.text(), "x\ny\n");
    assert_eq!(app.current.buffer.point(), 4);
    let mut one = with_region("q\na\na\n", 6, 2);
    one.run_other(super::DELETE_DUPLICATE_LINES);
    assert_eq!(one.text(), "q\na\n");
    assert_eq!(one.echo(), "Deleted 1 duplicate line");
    assert_eq!(one.current.buffer.point(), 2);
    let mut inside = with_region("a\na\n", 0, 3);
    inside.run_other(super::DELETE_DUPLICATE_LINES);
    assert_eq!(inside.text(), "a\n");
    assert_eq!(inside.current.buffer.point(), 2);
}

#[test]
fn needs_a_mark_and_a_buffer_that_can_change() {
    let mut app = App::new();
    let text = app.text();
    app.run_other(super::DELETE_DUPLICATE_LINES);
    assert_eq!(app.echo(), "The mark is not set now, so there is no region");
    let mut read_only = with_region("a\na\n", 0, 4);
    read_only.current.read_only = true;
    read_only.run_other(super::DELETE_DUPLICATE_LINES);
    assert_eq!(read_only.echo(), "Buffer is read-only");
    assert_eq!(read_only.text(), "a\na\n");
    assert_eq!(app.text(), text);
}
