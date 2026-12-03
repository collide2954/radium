use crate::buffer::Buffer;

fn text(buffer: &Buffer) -> String {
    buffer.document().rope().to_text()
}

fn at(text: &str, point: usize) -> Buffer {
    let mut buffer = Buffer::new("test", text);
    assert!(buffer.goto(point));
    buffer
}

#[test]
fn swaps_the_characters_around_the_point() {
    let mut buffer = at("abc", 1);
    assert!(buffer.transpose_chars());
    assert_eq!(text(&buffer), "bac");
    assert_eq!(buffer.point(), 2);
}

#[test]
fn swaps_the_two_characters_before_a_line_end() {
    let mut buffer = at("ab\n", 2);
    assert!(buffer.transpose_chars());
    assert_eq!(text(&buffer), "ba\n");
    assert_eq!(buffer.point(), 2);
    let mut wide = at("aé😀", 7);
    assert!(wide.transpose_chars());
    assert_eq!(text(&wide), "a😀é");
    assert_eq!(wide.point(), 7);
}

#[test]
fn refuses_at_the_start() {
    let mut buffer = at("ab", 0);
    assert!(!buffer.transpose_chars());
    let mut one = at("a", 1);
    assert!(!one.transpose_chars());
    assert_eq!(text(&one), "a");
}
