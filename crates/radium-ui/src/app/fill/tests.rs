use radium_keymap::key::{Key, KeyCode, Modifiers};
use radium_mode::mode::Mode;

use crate::app::App;

fn filled(mode: Mode, text: &str, point: usize) -> (String, usize) {
    let mut app = App::new();
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    app.press(Key::plain(KeyCode::Char('h')));
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('w')));
    app.current.mode = mode;
    assert!(app.current.buffer.insert(text).is_ok());
    assert!(app.current.buffer.goto(point));
    app.press(Key::new(Modifiers::META, KeyCode::Char('q')));
    (app.text(), app.current.buffer.point())
}

const LONG: &str = "one two three four five six seven eight nine ten eleven twelve thirteen";

#[test]
fn fills_a_comment_at_column_seventy() {
    let text = format!("x <- 1\n  # {LONG}\n  # end\ny <- 2\n");
    let (result, _) = filled(Mode::R, &text, 12);
    assert_eq!(
        result,
        "x <- 1\n  # one two three four five six seven eight nine ten eleven twelve\n  # thirteen end\ny <- 2\n"
    );
}

#[test]
fn keeps_the_point_on_its_word() {
    let text = "# alpha\n# beta gamma\n";
    let (result, point) = filled(Mode::R, text, text.find("mma").unwrap_or(0));
    assert_eq!(result, "# alpha beta gamma\n");
    assert_eq!(point, result.find("mma").unwrap_or(0));
}

#[test]
fn fills_each_roxygen_field_alone() {
    let text = "#' Add one\n#' to x.\n#'\n#' @param x a\n#'   vector\n#' @return y\nf <- 1\n";
    let (header, _) = filled(Mode::R, text, 4);
    assert_eq!(
        header,
        "#' Add one to x.\n#'\n#' @param x a\n#'   vector\n#' @return y\nf <- 1\n"
    );
    let (field, _) = filled(Mode::R, text, text.find("vector").unwrap_or(0));
    assert_eq!(
        field,
        "#' Add one\n#' to x.\n#'\n#' @param x a vector\n#' @return y\nf <- 1\n"
    );
}

#[test]
fn fills_prose_between_blank_lines() {
    let text = format!("Title\n\n{LONG} {LONG}\nend\n\nNext\n");
    let (result, _) = filled(Mode::Text, &text, 8);
    let lines: Vec<&str> = result.lines().collect();
    assert_eq!(lines[0..2], ["Title", ""]);
    assert!(lines.iter().all(|line| line.chars().count() <= 70));
    assert_eq!(lines[lines.len() - 2..], ["", "Next"]);
    assert_eq!(lines[4], "twelve thirteen end");
}

#[test]
fn keeps_r_code_and_directories() {
    let text = "x <- c(1,\n  2)\n";
    assert_eq!(filled(Mode::R, text, 2).0, text);
    assert_eq!(filled(Mode::Directory, "  a\n  b\n", 0).0, "  a\n  b\n");
}

#[test]
fn keeps_markdown_headings_and_fences_apart() {
    let text = "# Title\nsome text\nmore   \n```{r}\nx\n";
    let end = text.find("more").unwrap_or(0) + 7;
    let (result, point) = filled(Mode::Markdown, text, end);
    assert_eq!(result, "# Title\nsome text more\n```{r}\nx\n");
    assert_eq!(point, "# Title\nsome text more".len());
}
