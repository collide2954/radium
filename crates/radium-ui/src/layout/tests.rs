use radium_face::{Face, Run};

use super::{Piece, layout};

fn piece(text: &str, face: Face, point: bool) -> Piece {
    Piece {
        text: text.to_owned(),
        face,
        point,
    }
}

fn run(face: Face, length: usize) -> Run {
    Run { face, length }
}

#[test]
fn splits_runs_into_lines() {
    let lines = layout("ab\ncd", &[run(Face::Keyword, 3), run(Face::String, 2)], 5);
    assert_eq!(
        lines,
        [
            vec![piece("ab", Face::Keyword, false)],
            vec![
                piece("cd", Face::String, false),
                piece(" ", Face::Default, true)
            ],
        ]
    );
}

#[test]
fn marks_the_character_at_the_point() {
    let lines = layout("xéz", &[run(Face::Default, 4)], 1);
    assert_eq!(
        lines,
        [vec![
            piece("x", Face::Default, false),
            piece("é", Face::Default, true),
            piece("z", Face::Default, false),
        ]]
    );
}

#[test]
fn shows_the_point_at_a_line_end() {
    let lines = layout(
        "a\nb",
        &[
            run(Face::Default, 1),
            run(Face::Default, 1),
            run(Face::Number, 1),
        ],
        1,
    );
    assert_eq!(
        lines,
        [
            vec![
                piece("a", Face::Default, false),
                piece(" ", Face::Default, true)
            ],
            vec![piece("b", Face::Number, false)],
        ]
    );
}

#[test]
fn keeps_empty_lines_and_empty_text() {
    assert_eq!(layout("", &[], 0), [vec![piece(" ", Face::Default, true)]]);
    let lines = layout("\n\n", &[run(Face::Default, 1), run(Face::Default, 1)], 1);
    assert_eq!(
        lines,
        [vec![], vec![piece(" ", Face::Default, true)], vec![],]
    );
}

#[test]
fn survives_runs_that_do_not_fit_the_text() {
    let lines = layout("abc", &[run(Face::Number, 10)], 9);
    assert_eq!(lines, [vec![piece("abc", Face::Number, false)]]);
    let lines = layout("abc", &[run(Face::Number, 1)], 0);
    assert_eq!(
        lines,
        [vec![
            piece("a", Face::Number, true),
            piece("bc", Face::Default, false),
        ]]
    );
}
