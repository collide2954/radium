use super::super::{MAX_CHUNK, Rope};

fn sample() -> String {
    "aé😀\nb\n\nxyz"
        .chars()
        .cycle()
        .take(3 * MAX_CHUNK)
        .collect()
}

#[test]
fn gives_the_byte_at_an_offset() {
    let text = sample();
    let rope = Rope::from_text(&text);
    for (offset, byte) in text.bytes().enumerate() {
        assert_eq!(rope.byte_at(offset), Some(byte));
    }
    assert_eq!(rope.byte_at(text.len()), None);
}

#[test]
fn finds_the_next_and_the_previous_boundary() {
    let text = sample();
    let rope = Rope::from_text(&text);
    for offset in 0..=text.len() {
        let next = (offset + 1..=text.len()).find(|at| text.is_char_boundary(*at));
        assert_eq!(rope.next_boundary(offset), next, "{offset}");
        let floor = (0..=offset)
            .rev()
            .find(|at| text.is_char_boundary(*at))
            .unwrap();
        assert_eq!(rope.floor_boundary(offset), floor, "{offset}");
    }
    assert_eq!(rope.floor_boundary(text.len() + 5), text.len());
}

#[test]
fn finds_the_end_of_each_line() {
    let text = sample();
    let rope = Rope::from_text(&text);
    let mut start = 0;
    let lines: Vec<&str> = text.split('\n').collect();
    for (line, line_text) in lines.iter().enumerate() {
        assert_eq!(rope.line_end(line), Some(start + line_text.len()), "{line}");
        start += line_text.len() + 1;
    }
    assert_eq!(rope.line_end(lines.len()), None);
    assert_eq!(Rope::new().line_end(0), Some(0));
}
