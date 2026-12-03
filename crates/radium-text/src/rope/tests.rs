use super::{EditError, MAX_CHUNK, Rope};
use crate::span::Span;

fn sample(length: usize) -> String {
    "aé€😀\n"
        .chars()
        .cycle()
        .scan(0, |size, c| {
            *size += c.len_utf8();
            (*size <= length).then_some(c)
        })
        .collect()
}

fn assert_chunks_are_valid(rope: &Rope) {
    for chunk in &rope.chunks {
        assert_ne!(chunk.as_str(), "");
        assert!(chunk.len() <= MAX_CHUNK);
    }
}

#[test]
fn starts_empty() {
    assert_eq!(Rope::default().to_text(), "");
    let rope = Rope::new();
    assert_eq!(rope.len(), 0);
    assert!(rope.is_empty());
    assert_eq!(rope.to_text(), "");
    assert_eq!(rope.chunks.len(), 0);
}

#[test]
fn keeps_a_short_text_in_one_chunk() {
    let rope = Rope::from_text("x <- 1\n");
    assert_eq!(rope.to_text(), "x <- 1\n");
    assert_eq!(rope.len(), 7);
    assert!(!rope.is_empty());
    assert_eq!(rope.chunks.len(), 1);
}

#[test]
fn divides_a_long_text_at_char_boundaries() {
    for length in [
        MAX_CHUNK - 1,
        MAX_CHUNK,
        MAX_CHUNK + 1,
        3 * MAX_CHUNK + 7,
        10_000,
    ] {
        let text = sample(length);
        let rope = Rope::from_text(&text);
        assert_eq!(rope.to_text(), text);
        assert_eq!(rope.len(), text.len());
        assert_chunks_are_valid(&rope);
    }
}

#[test]
fn makes_no_chunk_for_the_empty_text() {
    assert_eq!(Rope::from_text("").chunks.len(), 0);
}

#[test]
fn agrees_with_std_about_char_boundaries() {
    let text = sample(3 * MAX_CHUNK + 5);
    let rope = Rope::from_text(&text);
    for offset in 0..=text.len() + 2 {
        assert_eq!(
            rope.is_char_boundary(offset),
            text.is_char_boundary(offset),
            "{offset}"
        );
    }
    assert!(Rope::new().is_char_boundary(0));
    assert!(!Rope::new().is_char_boundary(1));
}

fn span(start: usize, end: usize) -> Span {
    Span::new(start, end).unwrap()
}

#[test]
fn inserts_into_the_empty_rope() {
    let mut rope = Rope::new();
    assert_eq!(rope.replace(Span::empty(0), "abc"), Ok(()));
    assert_eq!(rope.to_text(), "abc");
    assert_eq!(rope.len(), 3);
}

#[test]
fn replaces_spans_like_std() {
    let text = sample(4 * MAX_CHUNK + 3);
    let boundaries: Vec<usize> = (0..=text.len())
        .filter(|offset| text.is_char_boundary(*offset))
        .collect();
    let inserts = ["", "x", "é€", &sample(MAX_CHUNK + 9)];
    for (step, start) in boundaries.iter().step_by(97).enumerate() {
        for end in boundaries.iter().filter(|end| *end >= start).step_by(331) {
            let insert = inserts[step % inserts.len()];
            let mut rope = Rope::from_text(&text);
            let mut expected = text.clone();
            expected.replace_range(*start..*end, insert);
            assert_eq!(rope.replace(span(*start, *end), insert), Ok(()));
            assert_eq!(rope.to_text(), expected, "{start}..{end}");
            assert_eq!(rope.len(), expected.len());
            assert_chunks_are_valid(&rope);
        }
    }
}

#[test]
fn removes_all_text() {
    let text = sample(2 * MAX_CHUNK + 1);
    let mut rope = Rope::from_text(&text);
    assert_eq!(rope.replace(span(0, text.len()), ""), Ok(()));
    assert!(rope.is_empty());
    assert_eq!(rope.chunks.len(), 0);
}

#[test]
fn keeps_many_small_edits() {
    let mut rope = Rope::new();
    let mut expected = String::new();
    for round in 0..3000 {
        let at = (round * 7) % (expected.len() + 1);
        let at = (0..=at)
            .rev()
            .find(|offset| expected.is_char_boundary(*offset))
            .unwrap();
        let insert = if round % 3 == 0 { "é" } else { "ab\n" };
        expected.insert_str(at, insert);
        assert_eq!(rope.replace(Span::empty(at), insert), Ok(()));
    }
    assert_eq!(rope.to_text(), expected);
    assert_chunks_are_valid(&rope);
}

#[test]
fn refuses_spans_outside_the_text() {
    let mut rope = Rope::from_text("abc");
    assert_eq!(rope.replace(span(1, 4), "x"), Err(EditError::OutOfRange));
    assert_eq!(rope.to_text(), "abc");
}

#[test]
fn refuses_spans_inside_a_char() {
    let mut rope = Rope::from_text("aé");
    assert_eq!(
        rope.replace(span(2, 3), "x"),
        Err(EditError::NotCharBoundary)
    );
    assert_eq!(
        rope.replace(span(0, 2), "x"),
        Err(EditError::NotCharBoundary)
    );
    assert_eq!(rope.to_text(), "aé");
}
