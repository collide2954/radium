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
fn moves_back_to_the_indentation() {
    let mut buffer = at("x\n \t  y <- 1\n", 9);
    buffer.back_to_indentation();
    assert_eq!(buffer.point(), 6);
    let mut blank = at("x\n   ", 3);
    blank.back_to_indentation();
    assert_eq!(blank.point(), 5);
}

#[test]
fn deletes_the_blanks_around_the_point() {
    let mut buffer = at("a  \t b", 3);
    assert!(buffer.delete_horizontal_space());
    assert_eq!(text(&buffer), "ab");
    assert_eq!(buffer.point(), 1);
    assert!(!buffer.delete_horizontal_space());
    assert_eq!(text(&buffer), "ab");
}

#[test]
fn leaves_just_one_space() {
    let mut buffer = at("a \t  b", 2);
    assert!(buffer.just_one_space());
    assert_eq!(text(&buffer), "a b");
    assert_eq!(buffer.point(), 2);
    let mut one = at("a b", 1);
    assert!(one.just_one_space());
    assert_eq!(one.point(), 2);
    assert!(!one.undo());
    let mut none = at("ab", 1);
    assert!(none.just_one_space());
    assert_eq!(text(&none), "a b");
    assert_eq!(none.point(), 2);
}

#[test]
fn opens_a_line_after_the_point() {
    let mut buffer = at("ab", 1);
    assert!(buffer.open_line());
    assert_eq!(text(&buffer), "a\nb");
    assert_eq!(buffer.point(), 1);
}

#[test]
fn kills_a_span_on_char_boundaries_only() {
    let mut buffer = at("aé b", 0);
    assert_eq!(buffer.kill_span(0, 2), None);
    assert_eq!(buffer.kill_span(2, 2), None);
    assert_eq!(buffer.kill_span(3, 9), None);
    assert_eq!(buffer.kill_span(0, 3), Some("aé".to_owned()));
    assert_eq!(text(&buffer), " b");
}

#[test]
fn joins_the_line_to_the_line_before() {
    let mut buffer = at("f(a,  \n    b)\n", 10);
    assert!(buffer.delete_indentation());
    assert_eq!(text(&buffer), "f(a, b)\n");
    assert_eq!(buffer.point(), 4);
    let mut open = at("f(\n  a)", 5);
    assert!(open.delete_indentation());
    assert_eq!(text(&open), "f(a)");
    let mut close = at("f(a\n  )", 5);
    assert!(close.delete_indentation());
    assert_eq!(text(&close), "f(a)");
    let mut empty = at("x\n\n", 2);
    assert!(empty.delete_indentation());
    assert_eq!(text(&empty), "x\n");
    let mut first = at("a b", 2);
    assert!(!first.delete_indentation());
    assert_eq!(text(&first), "a b");
}
