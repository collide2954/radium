use super::Document;
use crate::rope::EditError;
use crate::span::Span;

fn span(start: usize, end: usize) -> Span {
    Span::new(start, end).unwrap()
}

fn text_of(document: &Document) -> String {
    document.rope().to_text()
}

#[test]
fn starts_with_the_text_and_no_history() {
    let mut document = Document::new("x <- 1\n");
    assert_eq!(text_of(&document), "x <- 1\n");
    assert!(!document.undo());
    assert!(!document.redo());
    assert_eq!(text_of(&document), "x <- 1\n");
}

#[test]
fn undoes_and_redoes_an_edit() {
    let mut document = Document::new("x <- 1\n");
    assert_eq!(document.edit(span(5, 6), "42"), Ok(()));
    assert_eq!(text_of(&document), "x <- 42\n");
    assert!(document.undo());
    assert_eq!(text_of(&document), "x <- 1\n");
    assert!(document.redo());
    assert_eq!(text_of(&document), "x <- 42\n");
    assert!(!document.redo());
}

#[test]
fn undoes_many_edits_in_reverse_order() {
    let mut document = Document::new("");
    let mut versions = vec![String::new()];
    for round in 0..200 {
        let current = versions.last().unwrap().clone();
        let at = (round * 13) % (current.len() + 1);
        let at = (0..=at)
            .rev()
            .find(|offset| current.is_char_boundary(*offset))
            .unwrap();
        let end = (at..=current.len().min(at + 2))
            .rev()
            .find(|offset| current.is_char_boundary(*offset))
            .unwrap();
        let insert = if round % 2 == 0 { "é\n" } else { "abc" };
        assert_eq!(document.edit(span(at, end), insert), Ok(()));
        let mut next = current.clone();
        next.replace_range(at..end, insert);
        versions.push(next);
    }
    for version in versions.iter().rev().skip(1) {
        assert!(document.undo());
        assert_eq!(&text_of(&document), version);
    }
    assert!(!document.undo());
    for version in versions.iter().skip(1) {
        assert!(document.redo());
        assert_eq!(&text_of(&document), version);
    }
}

#[test]
fn keeps_both_branches_after_an_undo() {
    let mut document = Document::new("a");
    assert_eq!(document.edit(Span::empty(1), "b"), Ok(()));
    assert!(document.undo());
    assert_eq!(document.edit(Span::empty(1), "c"), Ok(()));
    assert_eq!(text_of(&document), "ac");
    assert!(document.undo());
    assert_eq!(text_of(&document), "a");
    assert!(document.redo());
    assert_eq!(text_of(&document), "ac");
}

#[test]
fn keeps_the_history_when_an_edit_fails() {
    let mut document = Document::new("aé");
    assert_eq!(document.edit(span(0, 9), "x"), Err(EditError::OutOfRange));
    assert_eq!(
        document.edit(span(2, 3), "x"),
        Err(EditError::NotCharBoundary)
    );
    assert_eq!(text_of(&document), "aé");
    assert!(!document.undo());
}

#[test]
fn joins_an_insertion_with_the_one_before() {
    let mut document = Document::new("x");
    assert!(!document.join_last());
    assert_eq!(document.edit(span(1, 1), "a"), Ok(()));
    assert!(!document.join_last());
    assert_eq!(document.edit(span(2, 2), "é"), Ok(()));
    assert!(document.join_last());
    assert_eq!(document.edit(span(4, 4), "c"), Ok(()));
    assert!(document.join_last());
    assert_eq!(text_of(&document), "xaéc");
    assert!(document.undo());
    assert_eq!(text_of(&document), "x");
    assert!(document.redo());
    assert_eq!(text_of(&document), "xaéc");
}

#[test]
fn joins_only_an_insertion_at_the_end_of_the_last() {
    let mut document = Document::new("abc");
    assert_eq!(document.edit(span(1, 2), "X"), Ok(()));
    assert_eq!(document.edit(span(0, 0), "Y"), Ok(()));
    assert!(!document.join_last());
    assert_eq!(document.edit(span(1, 2), ""), Ok(()));
    assert!(!document.join_last());
    assert!(document.undo());
    assert!(document.undo());
    assert_eq!(document.edit(span(1, 1), "Z"), Ok(()));
    assert!(!document.join_last());
    assert!(document.undo());
    assert!(document.redo());
    assert_eq!(text_of(&document), "aZXc");
}

#[test]
fn joins_deletions_on_each_side() {
    let mut document = Document::new("abcdef");
    assert_eq!(document.edit(span(4, 5), ""), Ok(()));
    assert_eq!(document.edit(span(3, 4), ""), Ok(()));
    assert!(document.join_last());
    assert_eq!(document.edit(span(1, 2), ""), Ok(()));
    assert!(!document.join_last());
    assert_eq!(document.edit(span(1, 2), ""), Ok(()));
    assert!(document.join_last());
    assert_eq!(text_of(&document), "af");
    assert!(document.undo());
    assert_eq!(text_of(&document), "abcf");
    assert!(document.undo());
    assert_eq!(text_of(&document), "abcdef");
}

#[test]
fn joins_deletions_of_wide_characters() {
    let mut document = Document::new("xé€y");
    assert_eq!(document.edit(span(3, 6), ""), Ok(()));
    assert_eq!(document.edit(span(1, 3), ""), Ok(()));
    assert!(document.join_last());
    assert_eq!(document.edit(span(1, 1), "z"), Ok(()));
    assert!(document.join_last());
    assert_eq!(text_of(&document), "xzy");
    assert!(document.undo());
    assert_eq!(text_of(&document), "xé€y");
}
