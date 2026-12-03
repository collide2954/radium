use crate::buffer::Buffer;

const TEXT: &str = "a <- 1\nb <- 2\n\n  \nc <- 3\n";

fn at(text: &str, point: usize) -> Buffer {
    let mut buffer = Buffer::new("test", text);
    assert!(buffer.goto(point));
    buffer
}

#[test]
fn moves_to_the_blank_line_after_the_paragraph() {
    let mut buffer = at(TEXT, 2);
    buffer.forward_paragraph();
    assert_eq!(buffer.point(), 14);
    buffer.forward_paragraph();
    assert_eq!(buffer.point(), 25);
    buffer.forward_paragraph();
    assert_eq!(buffer.point(), 25);
    let mut last = at("x\ny", 0);
    last.forward_paragraph();
    assert_eq!(last.point(), 3);
}

#[test]
fn moves_to_the_blank_line_before_the_paragraph() {
    let mut buffer = at(TEXT, 21);
    buffer.backward_paragraph();
    assert_eq!(buffer.point(), 15);
    buffer.backward_paragraph();
    assert_eq!(buffer.point(), 0);
    buffer.backward_paragraph();
    assert_eq!(buffer.point(), 0);
    let mut top = at("\n\nx", 3);
    top.backward_paragraph();
    assert_eq!(top.point(), 1);
}
