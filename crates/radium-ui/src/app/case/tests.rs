use radium_keymap::key::{Key, KeyCode, Modifiers};
use radium_mode::mode::Mode;

use super::capitalized;
use crate::app::App;

fn with_text(text: &str) -> (App, usize) {
    let mut app = App::new();
    app.press(Key::new(Modifiers::META, KeyCode::Char('>')));
    let start = app.text().len();
    assert!(app.current.buffer.insert(text).is_ok());
    assert!(app.current.buffer.goto(start));
    (app, start)
}

fn meta(app: &mut App, letter: char) {
    app.press(Key::new(Modifiers::META, KeyCode::Char(letter)));
}

#[test]
fn capitalizes_each_word() {
    assert_eq!(capitalized(" hELLO wORLD"), " Hello World");
    assert_eq!(capitalized("éCOLE_x2"), "École_X2");
}

#[test]
fn changes_the_case_of_the_next_words() {
    let (mut app, start) = with_text("read_csv tidyr ÉTÉ");
    meta(&mut app, 'u');
    assert!(app.text().ends_with("\nREAD_csv tidyr ÉTÉ"));
    assert_eq!(app.current.buffer.point(), start + 4);
    meta(&mut app, 'c');
    assert!(app.text().ends_with("\nREAD_Csv tidyr ÉTÉ"));
    meta(&mut app, 'c');
    meta(&mut app, 'l');
    assert!(app.text().ends_with("\nREAD_Csv Tidyr été"));
    assert_eq!(app.current.buffer.point(), app.text().len());
    assert!(app.current.buffer.undo());
    assert!(app.text().ends_with("\nREAD_Csv Tidyr ÉTÉ"));
}

#[test]
fn keeps_the_text_at_the_end_and_in_a_directory_buffer() {
    let (mut app, start) = with_text("ab");
    assert!(app.current.buffer.goto(start + 2));
    meta(&mut app, 'u');
    assert!(app.text().ends_with("\nab"));
    app.current.mode = Mode::Directory;
    assert!(app.current.buffer.goto(start));
    meta(&mut app, 'u');
    assert!(app.text().ends_with("\nab"));
    assert_eq!(app.echo(), "Buffer is read-only");
}
