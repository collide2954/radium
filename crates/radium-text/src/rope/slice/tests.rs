use super::super::{EditError, MAX_CHUNK, Rope};
use crate::span::Span;

fn sample(length: usize) -> String {
    "aé€😀\nxyz"
        .chars()
        .cycle()
        .scan(0, |size, c| {
            *size += c.len_utf8();
            (*size <= length).then_some(c)
        })
        .collect()
}

#[test]
fn gives_the_text_of_each_span() {
    let text = sample(3 * MAX_CHUNK + 17);
    let rope = Rope::from_text(&text);
    let boundaries: Vec<usize> = (0..=text.len())
        .filter(|offset| text.is_char_boundary(*offset))
        .collect();
    for start in boundaries.iter().step_by(41) {
        for end in boundaries.iter().filter(|end| *end >= start).step_by(53) {
            let span = Span::new(*start, *end).unwrap();
            assert_eq!(
                rope.slice(span).as_deref(),
                Ok(&text[*start..*end]),
                "{start}..{end}"
            );
        }
    }
}

#[test]
fn gives_the_empty_text_at_the_end() {
    let rope = Rope::from_text("ab");
    assert_eq!(rope.slice(Span::empty(2)).as_deref(), Ok(""));
    assert_eq!(Rope::new().slice(Span::empty(0)).as_deref(), Ok(""));
}

#[test]
fn refuses_bad_spans() {
    let rope = Rope::from_text("aé");
    assert_eq!(
        rope.slice(Span::new(0, 4).unwrap()),
        Err(EditError::OutOfRange)
    );
    assert_eq!(
        rope.slice(Span::new(2, 3).unwrap()),
        Err(EditError::NotCharBoundary)
    );
    assert_eq!(
        rope.slice(Span::new(0, 2).unwrap()),
        Err(EditError::NotCharBoundary)
    );
}
