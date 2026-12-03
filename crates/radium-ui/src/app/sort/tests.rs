use radium_keymap::key::{Key, KeyCode, Modifiers};
use radium_mode::mode::Mode;

use super::{REVERSE_REGION, SORT_LINES};
use crate::app::App;

fn run_on(name: &str, text: &str, start: usize, end: usize) -> App {
    let mut app = App::new();
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('h')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('w')));
    assert!(app.current.buffer.insert(text).is_ok());
    assert!(app.current.buffer.goto(start));
    app.current.buffer.set_mark();
    assert!(app.current.buffer.goto(end));
    app.run_other(name);
    app
}

#[test]
fn sorts_the_lines_of_the_region() {
    let text = "library(stats)\nlibrary(R6)\nlibrary(dplyr)\nx <- 1\n";
    let end = text.find("x <-").unwrap_or(0);
    let mut app = run_on(SORT_LINES, text, 0, end);
    assert_eq!(
        app.text(),
        "library(R6)\nlibrary(dplyr)\nlibrary(stats)\nx <- 1\n"
    );
    assert_eq!(app.current.buffer.point(), end);
    assert!(app.current.buffer.undo());
    assert_eq!(app.text(), text);
}

#[test]
fn keeps_the_line_feeds_in_place() {
    let app = run_on(SORT_LINES, "b\nc\na", 0, 5);
    assert_eq!(app.text(), "a\nb\nc");
}

#[test]
fn reverses_the_lines_of_the_region() {
    let app = run_on(REVERSE_REGION, "one\ntwo\nthree\n", 14, 0);
    assert_eq!(app.text(), "three\ntwo\none\n");
}

#[test]
fn needs_a_mark_and_a_buffer_that_can_change() {
    let mut app = App::new();
    app.run_other(SORT_LINES);
    assert_eq!(app.echo(), "The mark is not set now, so there is no region");
    let mut directory = run_on(SORT_LINES, "b\na\n", 0, 0);
    directory.current.mode = Mode::Directory;
    directory.run_other(REVERSE_REGION);
    assert_eq!(directory.echo(), "Buffer is read-only");
}
