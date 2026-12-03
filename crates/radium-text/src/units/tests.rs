use super::{Unit, count_units, find_unit};

#[test]
fn counts_the_line_feeds_before_an_end() {
    let bytes = b"a\nbc\n\nd";
    assert_eq!(count_units(bytes, 0, Unit::LineFeed), 0);
    assert_eq!(count_units(bytes, 1, Unit::LineFeed), 0);
    assert_eq!(count_units(bytes, 2, Unit::LineFeed), 1);
    assert_eq!(count_units(bytes, 6, Unit::LineFeed), 3);
    assert_eq!(count_units(bytes, 7, Unit::LineFeed), 3);
    assert_eq!(count_units(bytes, 99, Unit::LineFeed), 3);
}

#[test]
fn finds_the_line_feed_with_a_number() {
    let bytes = b"a\nbc\n\nd";
    assert_eq!(find_unit(bytes, 0, Unit::LineFeed), Ok(1));
    assert_eq!(find_unit(bytes, 1, Unit::LineFeed), Ok(4));
    assert_eq!(find_unit(bytes, 2, Unit::LineFeed), Ok(5));
    assert_eq!(find_unit(bytes, 3, Unit::LineFeed), Err(3));
    assert_eq!(find_unit(bytes, 9, Unit::LineFeed), Err(3));
    assert_eq!(find_unit(b"", 0, Unit::LineFeed), Err(0));
}

#[test]
fn counts_the_chars_before_an_end() {
    let bytes = "aé😀\nb".as_bytes();
    assert_eq!(count_units(bytes, 0, Unit::Char), 0);
    assert_eq!(count_units(bytes, 1, Unit::Char), 1);
    assert_eq!(count_units(bytes, 3, Unit::Char), 2);
    assert_eq!(count_units(bytes, 7, Unit::Char), 3);
    assert_eq!(count_units(bytes, 99, Unit::Char), 5);
}

#[test]
fn finds_the_char_with_a_number() {
    let bytes = "aé😀\nb".as_bytes();
    assert_eq!(find_unit(bytes, 0, Unit::Char), Ok(0));
    assert_eq!(find_unit(bytes, 1, Unit::Char), Ok(1));
    assert_eq!(find_unit(bytes, 2, Unit::Char), Ok(3));
    assert_eq!(find_unit(bytes, 3, Unit::Char), Ok(7));
    assert_eq!(find_unit(bytes, 4, Unit::Char), Ok(8));
    assert_eq!(find_unit(bytes, 5, Unit::Char), Err(5));
}
