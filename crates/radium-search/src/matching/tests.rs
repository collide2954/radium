use super::{find, insensitive};

#[test]
fn ignores_case_for_lower_case_input_only() {
    assert!(insensitive(b"read_csv"));
    assert!(insensitive(b""));
    assert!(!insensitive(b"readCSV"));
}

#[test]
fn finds_a_part_anywhere_in_the_text() {
    assert!(find(b"read_csv", b"csv", false));
    assert!(find(b"read_csv", b"CSV", true));
    assert!(!find(b"read_csv", b"CSV", false));
    assert!(!find(b"csv", b"read_csv", false));
}
