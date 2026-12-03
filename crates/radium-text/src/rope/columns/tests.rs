use super::super::{MAX_CHUNK, Rope};

fn sample(length: usize) -> String {
    "ab\ncé😀d\n\nxyz\n"
        .chars()
        .cycle()
        .scan(0, |size, c| {
            *size += c.len_utf8();
            (*size <= length).then_some(c)
        })
        .collect()
}

fn expected_column(text: &str, offset: usize) -> Option<usize> {
    text.is_char_boundary(offset).then(|| {
        let start = text[..offset].rfind('\n').map_or(0, |at| at + 1);
        text[start..offset].chars().count()
    })
}

#[test]
fn gives_the_column_of_each_offset() {
    let text = sample(3 * MAX_CHUNK + 17);
    let rope = Rope::from_text(&text);
    for offset in 0..=text.len() {
        assert_eq!(
            rope.column_of(offset),
            expected_column(&text, offset),
            "{offset}"
        );
    }
    assert_eq!(rope.column_of(text.len() + 1), None);
    assert_eq!(Rope::new().column_of(0), Some(0));
}

#[test]
fn gives_the_offset_of_each_column() {
    let text = sample(3 * MAX_CHUNK + 17);
    let rope = Rope::from_text(&text);
    let mut start = 0;
    let lines: Vec<&str> = text.split('\n').collect();
    for (line, line_text) in lines.iter().enumerate() {
        let ends = line_text
            .char_indices()
            .map(|(at, _)| at)
            .chain(std::iter::once(line_text.len()));
        for (column, at) in ends.enumerate() {
            assert_eq!(rope.offset_of_column(line, column), Some(start + at));
        }
        let past = line_text.chars().count() + 1;
        assert_eq!(rope.offset_of_column(line, past), None, "{line}");
        start += line_text.len() + 1;
    }
    assert_eq!(rope.offset_of_column(lines.len(), 0), None);
    assert_eq!(rope.offset_of_column(0, usize::MAX), None);
    assert_eq!(rope.offset_of_column(1, usize::MAX), None);
}
