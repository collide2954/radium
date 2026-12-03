use super::{LIMIT, excess_lines};

#[test]
fn accepts_a_file_at_the_limit() {
    let source = "x\n".repeat(LIMIT);
    assert_eq!(excess_lines(&source), None);
}

#[test]
fn refuses_a_file_over_the_limit() {
    let source = "x\n".repeat(LIMIT + 1);
    assert_eq!(excess_lines(&source), Some(LIMIT + 1));
}

#[test]
fn counts_a_last_line_without_a_line_feed() {
    let source = format!("{}x", "x\n".repeat(LIMIT));
    assert_eq!(excess_lines(&source), Some(LIMIT + 1));
}

#[test]
fn accepts_an_empty_file() {
    assert_eq!(excess_lines(""), None);
}
