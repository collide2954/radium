use super::Isearch;

const TEXT: &[u8] = b"an apple and a pear";

fn shown(search: &Isearch) -> (usize, bool, bool, bool) {
    let step = search.step();
    (step.point, step.found, step.wrapped, step.forward)
}

#[test]
fn moves_to_the_end_of_each_forward_match() {
    let mut search = Isearch::new(0, true);
    search.add(TEXT, b"a");
    assert_eq!(search.span(), Some((0, 1)));
    search.add(TEXT, b"p");
    assert_eq!(search.span(), Some((3, 5)));
    assert_eq!(search.string(), b"ap");
    search.repeat(TEXT, true);
    assert_eq!(shown(&search), (5, false, false, true));
    assert_eq!(search.span(), None);
    search.repeat(TEXT, true);
    assert_eq!(shown(&search), (5, true, true, true));
    assert!(search.back());
    assert!(search.back());
    assert!(search.back());
    assert_eq!(search.string(), b"a");
    assert!(search.back());
    assert_eq!(search.string(), b"");
    assert!(!search.back());
    assert_eq!(search.start(), 0);
}

#[test]
fn moves_to_the_start_of_each_backward_match() {
    let mut search = Isearch::new(19, false);
    search.add(TEXT, b"a");
    assert_eq!(shown(&search), (17, true, false, false));
    search.add(TEXT, "n".as_bytes());
    assert_eq!(search.span(), Some((9, 11)));
    search.repeat(TEXT, false);
    assert_eq!(shown(&search), (0, true, false, false));
    search.repeat(TEXT, false);
    assert_eq!(shown(&search), (0, false, false, false));
    search.repeat(TEXT, false);
    assert_eq!(shown(&search), (9, true, true, false));
}

#[test]
fn reverses_at_the_other_end_of_the_match() {
    let mut search = Isearch::new(0, true);
    search.add(TEXT, b"a");
    search.repeat(TEXT, false);
    assert_eq!(shown(&search), (0, true, false, false));
    search.repeat(TEXT, true);
    assert_eq!(shown(&search), (1, true, false, true));
}

#[test]
fn removes_the_failing_characters_on_recover() {
    let mut search = Isearch::new(0, true);
    search.add(TEXT, b"p");
    search.add(TEXT, b"x");
    search.add(TEXT, b"y");
    assert!(!search.step().found);
    search.recover();
    assert_eq!(search.string(), b"p");
    assert_eq!(shown(&search), (5, true, false, true));
}

#[test]
fn ignores_case_for_a_lower_case_string_only() {
    let text = b"Read the README";
    let mut search = Isearch::new(0, true);
    search.add(text, b"R");
    search.add(text, b"E");
    assert_eq!(search.span(), Some((9, 11)));
    let mut lower = Isearch::new(0, true);
    lower.add(text, b"read");
    assert_eq!(lower.span(), Some((0, 4)));
    lower.repeat(text, true);
    assert_eq!(lower.span(), Some((9, 13)));
}

#[test]
fn only_turns_around_without_a_string() {
    let mut search = Isearch::new(5, true);
    search.repeat(TEXT, true);
    assert_eq!(shown(&search), (5, true, false, true));
    search.repeat(TEXT, false);
    assert_eq!(shown(&search), (5, true, false, false));
    assert_eq!(search.span(), None);
}
