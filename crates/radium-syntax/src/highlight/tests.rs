use super::{Face, highlight};
use crate::parser::parse;

fn faces(text: &str) -> Vec<(Face, &str)> {
    let mut start = 0;
    highlight(&parse(text))
        .into_iter()
        .map(|run| {
            let piece = &text[start..start + run.length];
            start += run.length;
            (run.face, piece)
        })
        .filter(|(face, _)| *face != Face::Default)
        .collect()
}

#[test]
fn gives_faces_to_literals_and_comments() {
    assert_eq!(
        faces("x <- 1L # one\n'a'"),
        [
            (Face::Operator, "<-"),
            (Face::Number, "1L"),
            (Face::Comment, "# one"),
            (Face::String, "'a'"),
        ]
    );
}

#[test]
fn gives_faces_to_keywords_and_constants() {
    assert_eq!(
        faces("if (TRUE) NULL else NA"),
        [
            (Face::Keyword, "if"),
            (Face::Delimiter, "("),
            (Face::Constant, "TRUE"),
            (Face::Delimiter, ")"),
            (Face::Constant, "NULL"),
            (Face::Keyword, "else"),
            (Face::Constant, "NA"),
        ]
    );
}

#[test]
fn marks_the_names_of_called_functions() {
    assert_eq!(
        faces("f(g(x))"),
        [
            (Face::Function, "f"),
            (Face::Delimiter, "("),
            (Face::Function, "g"),
            (Face::Delimiter, "("),
            (Face::Delimiter, ")"),
            (Face::Delimiter, ")"),
        ]
    );
}

#[test]
fn does_not_mark_the_object_of_a_method_call() {
    assert_eq!(
        faces("a$b(1)"),
        [
            (Face::Operator, "$"),
            (Face::Delimiter, "("),
            (Face::Number, "1"),
            (Face::Delimiter, ")"),
        ]
    );
}

#[test]
fn marks_parameters() {
    assert_eq!(
        faces("function(x, y = 2) x"),
        [
            (Face::Keyword, "function"),
            (Face::Delimiter, "("),
            (Face::Parameter, "x"),
            (Face::Delimiter, ","),
            (Face::Parameter, "y"),
            (Face::Operator, "="),
            (Face::Number, "2"),
            (Face::Delimiter, ")"),
        ]
    );
}

#[test]
fn marks_errors() {
    assert_eq!(faces("`x %op 'open"), [(Face::Error, "`x %op 'open")]);
    assert_eq!(faces("x ` y"), [(Face::Error, "` y")]);
    assert_eq!(faces("\u{7}"), [(Face::Error, "\u{7}")]);
}

#[test]
fn covers_the_text_token_by_token() {
    let text = "f <- function(a = 1, ...) {\n  a[[1]] |> g()\n}\n";
    let tree = parse(text);
    let total: usize = highlight(&tree).iter().map(|run| run.length).sum();
    assert_eq!(total, text.len());
}
