use super::super::{MAX_CHUNK, Rope};

fn sample(length: usize) -> String {
    "ab\nc\n\né😀d\n"
        .chars()
        .cycle()
        .scan(0, |size, c| {
            *size += c.len_utf8();
            (*size <= length).then_some(c)
        })
        .collect()
}

fn starts(text: &str) -> Vec<usize> {
    std::iter::once(0)
        .chain(text.match_indices('\n').map(|(at, _)| at + 1))
        .collect()
}

#[test]
fn names_the_last_line() {
    assert_eq!(Rope::new().last_line(), 0);
    assert_eq!(Rope::from_text("a").last_line(), 0);
    assert_eq!(Rope::from_text("a\n").last_line(), 1);
    let text = sample(5 * MAX_CHUNK);
    assert_eq!(
        Rope::from_text(&text).last_line(),
        text.matches('\n').count()
    );
}

#[test]
fn finds_the_line_of_each_offset() {
    let text = sample(3 * MAX_CHUNK + 11);
    let rope = Rope::from_text(&text);
    for offset in 0..=text.len() {
        assert_eq!(
            rope.line_of(offset),
            Some(
                text.match_indices('\n')
                    .filter(|(at, _)| *at < offset)
                    .count()
            ),
            "{offset}"
        );
    }
    assert_eq!(rope.line_of(text.len() + 1), None);
}

#[test]
fn finds_the_start_of_each_line() {
    let text = sample(3 * MAX_CHUNK + 11);
    let rope = Rope::from_text(&text);
    let expected = starts(&text);
    for (line, start) in expected.iter().enumerate() {
        assert_eq!(rope.line_start(line), Some(*start), "{line}");
    }
    assert_eq!(rope.line_start(expected.len()), None);
    assert_eq!(Rope::new().line_start(0), Some(0));
    assert_eq!(Rope::new().line_start(1), None);
}
