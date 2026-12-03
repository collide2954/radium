use radium_keymap::key::{Key, KeyCode, Modifiers};

use crate::app::App;

fn with_text(text: &str) -> App {
    let mut app = App::new();
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('h')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('w')));
    let _inserted = app.current.buffer.insert(text);
    app.dispatcher.forget();
    app
}

fn control_x(app: &mut App, letter: char) {
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char(letter)));
}

fn mark_from(app: &mut App, mark: usize, point: usize) {
    let _at_mark = app.current.buffer.goto(mark);
    app.current.buffer.set_mark();
    let _at_point = app.current.buffer.goto(point);
}

#[test]
fn changes_the_case_of_the_region() {
    let mut app = with_text("one two three");
    mark_from(&mut app, 7, 4);
    control_x(&mut app, 'u');
    assert_eq!(app.text(), "one TWO three");
    assert_eq!(app.current.buffer.point(), 4);
    mark_from(&mut app, 13, 0);
    control_x(&mut app, 'l');
    assert_eq!(app.text(), "one two three");
    app.run_other(super::CAPITALIZE_REGION);
    assert_eq!(app.text(), "One Two Three");
    assert_eq!(app.current.buffer.point(), 0);
}

#[test]
fn needs_a_mark_and_a_buffer_that_can_change() {
    let mut app = App::new();
    let text = app.text();
    control_x(&mut app, 'u');
    assert_eq!(app.echo(), "The mark is not set now, so there is no region");
    mark_from(&mut app, 0, 3);
    app.current.read_only = true;
    control_x(&mut app, 'u');
    assert_eq!(app.echo(), "Buffer is read-only");
    assert_eq!(app.text(), text);
}
