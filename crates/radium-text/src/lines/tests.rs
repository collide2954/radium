use super::{count_line_feeds, find_line_feed};

#[test]
fn counts_the_line_feeds_before_an_end() {
    let bytes = b"a\nbc\n\nd";
    assert_eq!(count_line_feeds(bytes, 0), 0);
    assert_eq!(count_line_feeds(bytes, 1), 0);
    assert_eq!(count_line_feeds(bytes, 2), 1);
    assert_eq!(count_line_feeds(bytes, 6), 3);
    assert_eq!(count_line_feeds(bytes, 7), 3);
    assert_eq!(count_line_feeds(bytes, 99), 3);
}

#[test]
fn finds_the_line_feed_with_a_number() {
    let bytes = b"a\nbc\n\nd";
    assert_eq!(find_line_feed(bytes, 0), Ok(1));
    assert_eq!(find_line_feed(bytes, 1), Ok(4));
    assert_eq!(find_line_feed(bytes, 2), Ok(5));
    assert_eq!(find_line_feed(bytes, 3), Err(3));
    assert_eq!(find_line_feed(bytes, 9), Err(3));
    assert_eq!(find_line_feed(b"", 0), Err(0));
}
