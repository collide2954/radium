use super::{Outcome, Session};
use crate::command::Command;

#[test]
fn changes_the_blanks_and_opens_lines() {
    let mut session = Session::new("  a  \t b");
    assert_eq!(
        session.press("C-e M-m"),
        [
            Outcome::Ran(Command::MoveEndOfLine),
            Outcome::Ran(Command::BackToIndentation)
        ]
    );
    assert_eq!(session.buffer.point(), 2);
    session.press("C-f C-f M-SPC");
    assert_eq!(session.text(), "  a b");
    session.press("M-\\");
    assert_eq!(session.text(), "  ab");
    assert_eq!(
        session.press("M-\\"),
        [Outcome::Refused(Command::DeleteHorizontalSpace)]
    );
    session.press("C-o");
    assert_eq!(session.text(), "  a\nb");
    assert_eq!(session.buffer.point(), 3);
}

#[test]
fn joins_a_kill_of_the_window_with_the_last_kill() {
    let mut session = Session::new("ab\ncd");
    session.press("C-k C-x C-f");
    assert!(
        session
            .dispatcher
            .keep_window_kill(Some(" x".to_owned()), &mut session.ring)
    );
    assert_eq!(session.ring.len(), 1);
    assert_eq!(session.ring.current(), Some("ab x"));
    session.press("C-k");
    assert_eq!(session.ring.current(), Some("ab x\n"));
    assert!(!session.dispatcher.keep_window_kill(None, &mut session.ring));
    session.press("C-k");
    assert_eq!(session.ring.len(), 2);
}

#[test]
fn joins_lines_with_m_caret() {
    let mut session = Session::new("x <-\n  1");
    assert_eq!(
        session.press("M-> M-^"),
        [
            Outcome::Ran(Command::EndOfBuffer),
            Outcome::Ran(Command::DeleteIndentation)
        ]
    );
    assert_eq!(session.text(), "x <- 1");
    assert_eq!(
        session.press("M-^"),
        [Outcome::Refused(Command::DeleteIndentation)]
    );
}

#[test]
fn transposes_characters() {
    let mut session = Session::new("ab");
    assert_eq!(
        session.press("C-t"),
        [Outcome::Refused(Command::TransposeChars)]
    );
    session.press("C-f C-t");
    assert_eq!(session.text(), "ba");
}

#[test]
fn moves_over_paragraphs() {
    let mut session = Session::new("a\n\nb\n");
    assert_eq!(
        session.press("M-} M-} M-{ C-<up> C-<down>"),
        [
            Outcome::Ran(Command::ForwardParagraph),
            Outcome::Ran(Command::ForwardParagraph),
            Outcome::Ran(Command::BackwardParagraph),
            Outcome::Ran(Command::BackwardParagraph),
            Outcome::Ran(Command::ForwardParagraph)
        ]
    );
    assert_eq!(session.buffer.point(), 2);
}
