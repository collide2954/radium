use radium_keymap::key::{Key, KeyCode, Modifiers};

use super::COUNT_WORDS;
use crate::app::App;

fn with_text(text: &str) -> App {
    let mut app = App::new();
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('h')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('w')));
    assert!(app.current.buffer.insert(text).is_ok());
    assert!(app.current.buffer.goto(0));
    app
}

fn count_region(app: &mut App, start: usize, end: usize) -> String {
    assert!(app.current.buffer.goto(start));
    app.current.buffer.set_mark();
    assert!(app.current.buffer.goto(end));
    app.press(Key::new(Modifiers::META, KeyCode::Char('=')));
    app.echo().to_owned()
}

#[test]
fn counts_the_lines_words_and_characters_of_the_region() {
    let mut app = with_text("one two\nthree é");
    let text = app.text();
    assert_eq!(
        count_region(&mut app, 0, text.len()),
        "Region has 2 lines, 4 words, and 15 characters."
    );
    assert_eq!(app.text(), text);
}

#[test]
fn counts_one_of_each() {
    let mut app = with_text("word\n");
    assert_eq!(
        count_region(&mut app, 5, 0),
        "Region has 1 line, 1 word, and 5 characters."
    );
    assert_eq!(
        count_region(&mut app, 1, 2),
        "Region has 1 line, 1 word, and 1 character."
    );
    assert_eq!(
        count_region(&mut app, 2, 2),
        "Region has 0 lines, 0 words, and 0 characters."
    );
}

#[test]
fn needs_a_mark_for_the_region() {
    let mut app = App::new();
    app.press(Key::new(Modifiers::META, KeyCode::Char('=')));
    assert_eq!(app.echo(), "The mark is not set now, so there is no region");
}

#[test]
fn counts_the_buffer_or_the_active_region() {
    let mut app = with_text("a b,c");
    app.run_other(COUNT_WORDS);
    assert_eq!(app.echo(), "Buffer has 1 line, 3 words, and 5 characters.");
    app.current.buffer.set_mark();
    assert!(app.current.buffer.goto(1));
    app.run_other(COUNT_WORDS);
    assert_eq!(app.echo(), "Region has 1 line, 1 word, and 1 character.");
}
