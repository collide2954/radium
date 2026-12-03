use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};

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

fn mark_word(app: &mut App) {
    app.press(Key::new(Modifiers::META, KeyCode::Char('@')));
}

#[test]
fn marks_the_next_words() {
    let mut app = with_text("one two three");
    let _start = app.current.buffer.goto(0);
    mark_word(&mut app);
    assert_eq!(app.echo(), "Mark set");
    assert_eq!(app.current.buffer.mark(), Some(3));
    assert!(app.current.buffer.active());
    assert_eq!(app.current.buffer.point(), 0);
    mark_word(&mut app);
    assert_eq!(app.current.buffer.mark(), Some(7));
    assert_eq!(app.current.buffer.point(), 0);
}

#[test]
fn extends_the_region_backward_when_the_mark_is_before_the_point() {
    let mut app = with_text("one two three");
    let _start = app.current.buffer.goto(8);
    app.press(Key::new(
        Modifiers::CONTROL,
        KeyCode::Named(NamedKey::Space),
    ));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('e')));
    mark_word(&mut app);
    assert_eq!(app.current.buffer.mark(), Some(4));
    assert_eq!(app.current.buffer.point(), 13);
}

#[test]
fn marks_the_point_at_the_end() {
    let mut app = with_text("one");
    mark_word(&mut app);
    assert_eq!(app.current.buffer.mark(), Some(3));
    assert_eq!(app.current.buffer.point(), 3);
}
