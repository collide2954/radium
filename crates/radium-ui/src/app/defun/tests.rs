use radium_keymap::key::{Key, KeyCode, Modifiers};

use crate::app::App;

const SCRIPT: &str = "x <- 1\n\nf <- function() {\n  2\n}\n# end\ny\n";

fn with_text(text: &str) -> App {
    let mut app = App::new();
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('h')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('w')));
    assert!(app.current.buffer.insert(text).is_ok());
    app
}

fn press(app: &mut App, letter: char) -> usize {
    let both = Modifiers {
        control: true,
        meta: true,
        ..Modifiers::NONE
    };
    app.press(Key::new(both, KeyCode::Char(letter)));
    app.current.buffer.point()
}

fn at(text: &str, piece: &str) -> usize {
    text.find(piece).unwrap_or(usize::MAX)
}

#[test]
fn moves_back_to_each_top_level_expression() {
    let mut app = with_text(SCRIPT);
    assert_eq!(press(&mut app, 'a'), at(SCRIPT, "y\n"));
    assert_eq!(press(&mut app, 'a'), at(SCRIPT, "f <-"));
    assert_eq!(press(&mut app, 'a'), 0);
    assert_eq!(press(&mut app, 'a'), 0);
    assert!(app.current.buffer.goto(at(SCRIPT, "2")));
    assert_eq!(press(&mut app, 'a'), at(SCRIPT, "f <-"));
}

#[test]
fn moves_to_the_line_after_each_top_level_expression() {
    let mut app = with_text(SCRIPT);
    assert!(app.current.buffer.goto(0));
    assert_eq!(press(&mut app, 'e'), at(SCRIPT, "\nf"));
    assert_eq!(press(&mut app, 'e'), at(SCRIPT, "# end"));
    assert_eq!(press(&mut app, 'e'), SCRIPT.len());
    assert_eq!(press(&mut app, 'e'), SCRIPT.len());
}

#[test]
fn skips_blanks_and_a_comment_after_the_end() {
    let text = "a <- 1 # note\nb <- 2 ; c";
    let mut app = with_text(text);
    assert!(app.current.buffer.goto(0));
    assert_eq!(press(&mut app, 'e'), at(text, "b <-"));
    assert_eq!(press(&mut app, 'e'), at(text, "; c"));
}

#[test]
fn stays_outside_r_code() {
    let mut app = with_text("one\n\ntwo");
    app.current.mode = radium_mode::mode::Mode::Text;
    assert_eq!(press(&mut app, 'a'), "one\n\ntwo".len());
    assert!(app.current.buffer.goto(0));
    assert_eq!(press(&mut app, 'e'), 0);
}

const DOCUMENTED: &str = "x <- 1\n\n#' Add one\n#' @param y\nf <- function(y) {\n  y + 1\n}\n\nz\n";

fn marked(app: &mut App, at: usize) -> String {
    assert!(app.current.buffer.goto(at));
    press(app, 'h');
    let point = app.current.buffer.point();
    let mark = app.current.buffer.mark().unwrap_or(point);
    assert!(app.current.buffer.active());
    app.text()[point..mark].to_owned()
}

#[test]
fn marks_a_top_level_expression_with_its_comments() {
    let mut app = with_text(DOCUMENTED);
    assert_eq!(
        marked(&mut app, at(DOCUMENTED, "y + 1")),
        "\n#' Add one\n#' @param y\nf <- function(y) {\n  y + 1\n}\n"
    );
    assert_eq!(marked(&mut app, 0), "x <- 1\n");
    assert_eq!(marked(&mut app, at(DOCUMENTED, "\nz")), "\nz\n");
}

#[test]
fn marks_nothing_after_the_last_expression() {
    let mut app = with_text("x\n# end\n");
    assert!(app.current.buffer.goto(4));
    let before = app.current.buffer.mark();
    press(&mut app, 'h');
    assert_eq!(app.current.buffer.point(), 4);
    assert_eq!(app.current.buffer.mark(), before);
}
