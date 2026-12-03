use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};
use radium_mode::mode::Mode;

use crate::app::App;

fn with_text(text: &str) -> App {
    let mut app = App::new();
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('h')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('w')));
    assert!(app.current.buffer.insert(text).is_ok());
    app.dispatcher.forget();
    app
}

fn kill_whole_line(app: &mut App) {
    let keys = Modifiers {
        control: true,
        shift: true,
        ..Modifiers::NONE
    };
    app.press(Key::new(keys, KeyCode::Named(NamedKey::Backspace)));
}

#[test]
fn kills_the_line_with_its_line_feed() {
    let mut app = with_text("one\ntwo\nthree");
    assert!(app.current.buffer.goto(5));
    kill_whole_line(&mut app);
    assert_eq!(app.text(), "one\nthree");
    assert_eq!(app.current.buffer.point(), 4);
    assert_eq!(app.ring.current(), Some("two\n"));
    kill_whole_line(&mut app);
    assert_eq!(app.text(), "one\n");
    assert_eq!(app.ring.current(), Some("two\nthree"));
    kill_whole_line(&mut app);
    assert_eq!(app.text(), "one\n");
    assert_eq!(app.echo(), "End of buffer");
}

#[test]
fn starts_a_new_kill_after_another_command() {
    let mut app = with_text("a\nb\n");
    assert!(app.current.buffer.goto(0));
    kill_whole_line(&mut app);
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('f')));
    assert!(app.current.buffer.goto(0));
    kill_whole_line(&mut app);
    assert_eq!(app.ring.current(), Some("b\n"));
    assert_eq!(app.text(), "");
}

#[test]
fn refuses_a_directory_buffer() {
    let mut app = with_text("a\n");
    app.current.mode = Mode::Directory;
    kill_whole_line(&mut app);
    assert_eq!(app.text(), "a\n");
    assert_eq!(app.echo(), "Buffer is read-only");
}
