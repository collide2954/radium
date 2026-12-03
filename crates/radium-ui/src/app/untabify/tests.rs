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
fn turns_tabs_into_spaces_to_the_next_tab_stop() {
    let mut app = with_region("a\tb\n\t\tx", 0, 7);
    app.run_other(super::UNTABIFY);
    assert_eq!(app.text(), "a       b\n                x");
    assert_eq!(app.current.buffer.point(), 27);
}

#[test]
fn keeps_tabs_before_the_region_and_the_point_before_a_tab() {
    let mut app = with_region("ab\tc\n\td", 7, 5);
    app.run_other(super::UNTABIFY);
    assert_eq!(app.text(), "ab\tc\n        d");
    assert_eq!(app.current.buffer.point(), 5);
}

#[test]
fn needs_a_mark_and_a_buffer_that_can_change() {
    let mut app = App::new();
    app.run_other(super::UNTABIFY);
    assert_eq!(app.echo(), "The mark is not set now, so there is no region");
    let mut read_only = with_region("\t", 0, 1);
    read_only.current.read_only = true;
    read_only.run_other(super::UNTABIFY);
    assert_eq!(read_only.echo(), "Buffer is read-only");
    assert_eq!(read_only.text(), "\t");
}
