use radium_face::Face;

use super::{after, face_in, highlight};
use crate::parser::parse;
use crate::token::TokenKind;

fn faces(text: &str) -> Vec<(Face, &str)> {
    let mut start = 0;
    highlight(&parse(text), text)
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
fn gives_faces_to_tables_keys_and_values() {
    assert_eq!(
        faces("[server]\nport = 8080 # main\nname = \"radium\"\non = true\n"),
        [
            (Face::Delimiter, "["),
            (Face::Heading, "server"),
            (Face::Delimiter, "]"),
            (Face::Key, "port"),
            (Face::Operator, "="),
            (Face::Number, "8080"),
            (Face::Comment, "# main"),
            (Face::Key, "name"),
            (Face::Operator, "="),
            (Face::String, "\"radium\""),
            (Face::Key, "on"),
            (Face::Operator, "="),
            (Face::Constant, "true"),
        ]
    );
}

#[test]
fn gives_faces_to_arrays_of_tables() {
    assert_eq!(
        faces("[[a.'b']]"),
        [
            (Face::Delimiter, "["),
            (Face::Delimiter, "["),
            (Face::Heading, "a"),
            (Face::Delimiter, "."),
            (Face::Heading, "'b'"),
            (Face::Delimiter, "]"),
            (Face::Delimiter, "]"),
        ]
    );
}

#[test]
fn gives_faces_to_nested_values() {
    assert_eq!(
        faces("x = [1, 'a', {y = false}]"),
        [
            (Face::Key, "x"),
            (Face::Operator, "="),
            (Face::Delimiter, "["),
            (Face::Number, "1"),
            (Face::Delimiter, ","),
            (Face::String, "'a'"),
            (Face::Delimiter, ","),
            (Face::Delimiter, "{"),
            (Face::Key, "y"),
            (Face::Operator, "="),
            (Face::Constant, "false"),
            (Face::Delimiter, "}"),
            (Face::Delimiter, "]"),
        ]
    );
}

#[test]
fn gives_one_face_to_each_part_of_a_number() {
    assert_eq!(
        faces("f = +1.5e-3\nt = 1979-05-27 07:32:00Z"),
        [
            (Face::Key, "f"),
            (Face::Operator, "="),
            (Face::Number, "+"),
            (Face::Number, "1"),
            (Face::Number, "."),
            (Face::Number, "5e-3"),
            (Face::Key, "t"),
            (Face::Operator, "="),
            (Face::Number, "1979-05-27"),
            (Face::Number, "07"),
            (Face::Number, ":"),
            (Face::Number, "32"),
            (Face::Number, ":"),
            (Face::Number, "00Z"),
        ]
    );
}

#[test]
fn marks_errors() {
    assert_eq!(
        faces("= 1\na = 'x\n"),
        [
            (Face::Error, "="),
            (Face::Error, "1"),
            (Face::Key, "a"),
            (Face::Operator, "="),
            (Face::Error, "'x"),
        ]
    );
}

#[test]
fn makes_one_run_for_each_token() {
    let text = "a.b = [1, {c = 'd'}] # e\n[[f]]\ng = \"\"\"\nh\"\"\"\n";
    let runs = highlight(&parse(text), text);
    let total: usize = runs.iter().map(|run| run.length).sum();
    assert_eq!(total, text.len());
    assert!(runs.iter().all(|run| run.length > 0));
    assert!(
        highlight(&parse(text), "")
            .iter()
            .all(|run| run.face != Face::Constant)
    );
}

#[test]
fn marks_stray_tokens_and_stops_at_the_largest_offset() {
    assert_eq!(face_in(TokenKind::Colon, None, false, 0), Face::Error);
    assert_eq!(after(usize::MAX, 1), usize::MAX);
    assert_eq!(after(1, 2), 3);
}
