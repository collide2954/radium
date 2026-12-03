use super::{char_width, is_char_boundary, next_boundary, previous_boundary};

const TEXT: &str = "aé€😀";

#[test]
fn finds_the_width_of_each_lead_byte() {
    let bytes = TEXT.as_bytes();
    assert_eq!(char_width(bytes[0]), 1);
    assert_eq!(char_width(bytes[1]), 2);
    assert_eq!(char_width(bytes[3]), 3);
    assert_eq!(char_width(bytes[6]), 4);
    assert_eq!(char_width(bytes[2]), 0);
    assert_eq!(char_width(0xFF), 0);
}

#[test]
fn agrees_with_std_about_char_boundaries() {
    for offset in 0..=TEXT.len() + 1 {
        assert_eq!(
            is_char_boundary(TEXT.as_bytes(), offset),
            TEXT.is_char_boundary(offset),
            "{offset}"
        );
    }
}

#[test]
fn moves_to_the_next_boundary() {
    let bytes = TEXT.as_bytes();
    assert_eq!(next_boundary(bytes, 0), 1);
    assert_eq!(next_boundary(bytes, 1), 3);
    assert_eq!(next_boundary(bytes, 2), 3);
    assert_eq!(next_boundary(bytes, 6), 10);
    assert_eq!(next_boundary(bytes, 10), 10);
    assert_eq!(next_boundary(bytes, 99), 10);
}

#[test]
fn moves_to_the_previous_boundary() {
    let bytes = TEXT.as_bytes();
    assert_eq!(previous_boundary(bytes, 10), 6);
    assert_eq!(previous_boundary(bytes, 9), 6);
    assert_eq!(previous_boundary(bytes, 3), 1);
    assert_eq!(previous_boundary(bytes, 1), 0);
    assert_eq!(previous_boundary(bytes, 0), 0);
    assert_eq!(previous_boundary(bytes, 99), 10);
}
