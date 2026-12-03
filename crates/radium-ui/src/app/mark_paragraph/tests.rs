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

fn mark_paragraph(app: &mut App) {
    app.press(Key::new(Modifiers::META, KeyCode::Char('h')));
}

#[test]
fn marks_the_paragraph_around_the_point() {
    let mut app = with_text("a\nb\n\nc\nd\n\ne\n");
    let _inside = app.current.buffer.goto(7);
    mark_paragraph(&mut app);
    assert_eq!(app.current.buffer.point(), 4);
    assert_eq!(app.current.buffer.mark(), Some(9));
    assert!(app.current.buffer.active());
    assert_eq!(app.echo(), "");
    mark_paragraph(&mut app);
    assert_eq!(app.current.buffer.point(), 4);
    assert_eq!(app.current.buffer.mark(), Some(12));
}
