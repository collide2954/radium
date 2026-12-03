use super::Span;

#[test]
fn makes_a_span_only_when_the_start_is_not_after_the_end() {
    let span = Span::new(2, 5).unwrap();
    assert_eq!((span.start(), span.end(), span.len()), (2, 5, 3));
    assert_eq!(Span::new(5, 2), None);
    assert!(Span::new(4, 4).unwrap().is_empty());
}

#[test]
fn makes_an_empty_span_at_an_offset() {
    let span = Span::empty(7);
    assert_eq!((span.start(), span.end()), (7, 7));
    assert!(span.is_empty());
}

#[test]
fn contains_its_start_but_not_its_end() {
    let span = Span::new(2, 5).unwrap();
    assert!(!span.contains(1));
    assert!(span.contains(2));
    assert!(span.contains(4));
    assert!(!span.contains(5));
    assert!(!Span::empty(3).contains(3));
}

#[test]
fn compares_spans_by_their_offsets() {
    assert_eq!(Span::new(1, 2), Span::new(1, 2));
    assert_ne!(Span::new(1, 2), Span::new(1, 3));
}
