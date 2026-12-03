use radium_keymap::key::{Key, KeyCode, Modifiers};
use radium_mode::mode::Mode;

use super::toggle;
use crate::app::App;

fn control(letter: char) -> Key {
    Key::new(Modifiers::CONTROL, KeyCode::Char(letter))
}

fn comment_line(app: &mut App) {
    app.press(control('x'));
    app.press(control(';'));
}

#[test]
fn comments_lines_at_their_least_indentation() {
    assert_eq!(toggle("f(x)\n  y\n\nz"), "# f(x)\n#   y\n\n# z");
    assert_eq!(toggle("  a\n    b"), "  # a\n  #   b");
    assert_eq!(toggle("# a\nb"), "# # a\n# b");
}

#[test]
fn uncomments_lines_that_are_all_comments() {
    assert_eq!(toggle("# f(x)\n#   y\n\n# z"), "f(x)\n  y\n\nz");
    assert_eq!(toggle("  #a\n  # b"), "  a\n  b");
    assert_eq!(toggle("  \n"), "  \n");
}

#[test]
fn comments_the_line_and_moves_to_the_next() {
    let mut app = App::new();
    app.press(Key::new(Modifiers::META, KeyCode::Char('>')));
    for letter in "a\n  b".chars() {
        let code = if letter == '\n' {
            KeyCode::Named(radium_keymap::key::NamedKey::Return)
        } else if letter == ' ' {
            KeyCode::Named(radium_keymap::key::NamedKey::Space)
        } else {
            KeyCode::Char(letter)
        };
        app.press(Key::plain(code));
    }
    app.press(control('p'));
    comment_line(&mut app);
    assert!(app.text().ends_with("\n# a\n  b"));
    assert_eq!(app.current.buffer.point(), app.text().len() - 1);
    comment_line(&mut app);
    assert!(app.text().ends_with("\n# a\n  # b"));
    assert_eq!(app.current.buffer.point(), app.text().len() - 3);
}

#[test]
fn toggles_the_lines_of_the_region() {
    let mut app = App::new();
    app.press(control('x'));
    app.press(Key::plain(KeyCode::Char('h')));
    comment_line(&mut app);
    assert_eq!(
        app.text(),
        "This buffer is for R code that is not saved.\nType C-x C-f to open a file.\n\n"
    );
    app.press(control('x'));
    app.press(Key::plain(KeyCode::Char('h')));
    comment_line(&mut app);
    assert!(app.text().starts_with("# This buffer"));
}

#[test]
fn refuses_a_read_only_buffer() {
    let mut app = App::new();
    app.current.mode = Mode::Directory;
    comment_line(&mut app);
    assert_eq!(app.echo(), "Buffer is read-only");
    assert!(app.text().starts_with("# This buffer"));
}
