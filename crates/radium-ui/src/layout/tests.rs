use radium_face::{Face, Run};

use super::{Piece, Shade, Shades, layout};

fn piece(text: &str, face: Face, point: bool) -> Piece {
    Piece {
        text: text.to_owned(),
        face,
        point,
        shade: Shade::Plain,
    }
}

fn run(face: Face, length: usize) -> Run {
    Run { face, length }
}

#[test]
fn splits_runs_into_lines() {
    let lines = layout(
        "ab\ncd",
        &[run(Face::Keyword, 3), run(Face::String, 2)],
        5,
        &Shades::default(),
    );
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
    let lines = layout("xéz", &[run(Face::Default, 4)], 1, &Shades::default());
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
        &Shades::default(),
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
    assert_eq!(
        layout("", &[], 0, &Shades::default()),
        [vec![piece(" ", Face::Default, true)]]
    );
    let lines = layout(
        "\n\n",
        &[run(Face::Default, 1), run(Face::Default, 1)],
        1,
        &Shades::default(),
    );
    assert_eq!(
        lines,
        [vec![], vec![piece(" ", Face::Default, true)], vec![],]
    );
}

#[test]
fn survives_runs_that_do_not_fit_the_text() {
    let lines = layout("abc", &[run(Face::Number, 10)], 9, &Shades::default());
    assert_eq!(lines, [vec![piece("abc", Face::Number, false)]]);
    let lines = layout("abc", &[run(Face::Number, 1)], 0, &Shades::default());
    assert_eq!(
        lines,
        [vec![
            piece("a", Face::Number, true),
            piece("bc", Face::Default, false),
        ]]
    );
}

#[test]
fn shades_the_match_over_the_region() {
    let shades = Shades {
        found: Some((1, 3)),
        lazy: vec![(3, 4), (5, 6)],
        region: Some((0, 2)),
    };
    let lines = layout("abcde", &[run(Face::Default, 5)], 2, &shades);
    assert_eq!(
        lines,
        [vec![
            Piece {
                shade: Shade::Region,
                ..piece("a", Face::Default, false)
            },
            Piece {
                shade: Shade::Found,
                ..piece("b", Face::Default, false)
            },
            Piece {
                shade: Shade::Found,
                ..piece("c", Face::Default, true)
            },
            Piece {
                shade: Shade::Lazy,
                ..piece("d", Face::Default, false)
            },
            piece("e", Face::Default, false),
        ]]
    );
}
