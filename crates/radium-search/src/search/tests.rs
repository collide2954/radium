use super::{find_all, find_backward, find_forward};

#[test]
fn finds_the_first_match_at_or_after_an_offset() {
    let text = b"an apple and a pear";
    assert_eq!(find_forward(text, b"a", false, 0), Some(0));
    assert_eq!(find_forward(text, b"a", false, 1), Some(3));
    assert_eq!(find_forward(text, b"pear", false, 4), Some(15));
    assert_eq!(find_forward(text, b"pear", false, 16), None);
    assert_eq!(find_forward(text, b"plum", false, 0), None);
    assert_eq!(
        find_forward(text, b"a long needle that is too long", false, 0),
        None
    );
    assert_eq!(find_forward(text, b"r", false, 40), None);
}

#[test]
fn finds_the_last_match_that_ends_at_or_before_a_limit() {
    let text = b"an apple and a pear";
    assert_eq!(find_backward(text, b"a", false, 19), Some(17));
    assert_eq!(find_backward(text, b"a", false, 17), Some(13));
    assert_eq!(find_backward(text, b"an", false, 12), Some(9));
    assert_eq!(find_backward(text, b"an", false, 1), None);
    assert_eq!(find_backward(text, b"pear", false, 100), Some(15));
    assert_eq!(find_backward(text, b"plum", false, 100), None);
    assert_eq!(find_backward(b"ab", b"abc", false, 100), None);
}

#[test]
fn ignores_case_only_when_asked() {
    let text = b"Read the README";
    assert_eq!(find_forward(text, b"read", true, 0), Some(0));
    assert_eq!(find_forward(text, b"read", false, 0), None);
    assert_eq!(find_forward(text, b"README", false, 0), Some(9));
    assert_eq!(find_backward(text, b"read", true, 15), Some(9));
}

#[test]
fn finds_all_matches_inside_a_range() {
    let text = b"an apple and a pear";
    assert_eq!(find_all(text, b"a", false, 0, 19), [0, 3, 9, 13, 17]);
    assert_eq!(find_all(text, b"a", false, 1, 14), [3, 9, 13]);
    assert_eq!(find_all(b"aaaa", b"aa", false, 0, 4), [0, 2]);
    assert_eq!(find_all(text, b"an", false, 0, 10), [0]);
    assert_eq!(find_all(text, b"", false, 0, 19), []);
}
