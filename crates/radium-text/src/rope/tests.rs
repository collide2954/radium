use super::{MAX_CHUNK, Rope};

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
