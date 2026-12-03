use super::{Dispatcher, Outcome};
use crate::command::Command;
use radium_buffer::buffer::Buffer;
use radium_buffer::kill_ring::KillRing;
use radium_keymap::keymap::Keymap;
use radium_keymap::notation::read;

struct Session {
    dispatcher: Dispatcher,
    keymap: Keymap,
    buffer: Buffer,
    ring: KillRing,
}

impl Session {
    fn new(text: &str) -> Session {
        Session {
            dispatcher: Dispatcher::new(),
            keymap: Keymap::emacs(),
            buffer: Buffer::new("test", text),
            ring: KillRing::new(),
        }
    }

    fn press(&mut self, keys: &str) -> Vec<Outcome> {
        read(keys)
            .unwrap()
            .into_iter()
            .map(|key| {
                self.dispatcher
                    .press(key, &self.keymap, &mut self.buffer, &mut self.ring)
            })
            .collect()
    }

    fn text(&self) -> String {
        self.buffer.document().rope().to_text()
    }
}

#[test]
fn runs_bound_commands() {
    let mut session = Session::new("abc");
    assert_eq!(
        session.press("C-f C-f"),
        [
            Outcome::Ran(Command::ForwardChar),
            Outcome::Ran(Command::ForwardChar)
        ]
    );
    assert_eq!(session.buffer.point(), 2);
    assert_eq!(
        session.press("C-a"),
        [Outcome::Ran(Command::MoveBeginningOfLine)]
    );
    assert_eq!(session.buffer.point(), 0);
}

#[test]
fn reports_commands_that_cannot_act() {
    let mut session = Session::new("");
    assert_eq!(
        session.press("C-f"),
        [Outcome::Refused(Command::ForwardChar)]
    );
    assert_eq!(
        session.press("DEL"),
        [Outcome::Refused(Command::DeleteBackwardChar)]
    );
}

#[test]
fn inserts_plain_characters() {
    let mut session = Session::new("");
    session.press("h i RET S-x é");
    assert_eq!(session.text(), "hi\né");
    assert_eq!(
        session.press("SPC"),
        [Outcome::Ran(Command::SelfInsert(' '))]
    );
    assert_eq!(session.text(), "hi\né ");
}

#[test]
fn waits_for_the_rest_of_a_prefix() {
    let mut session = Session::new("ab");
    session.press("C-f");
    session.press("C-SPC");
    assert_eq!(session.press("C-f"), [Outcome::Ran(Command::ForwardChar)]);
    assert_eq!(
        session.press("C-x C-x"),
        [
            Outcome::Pending("C-x".to_owned()),
            Outcome::Ran(Command::ExchangePointAndMark)
        ]
    );
    assert_eq!(session.buffer.point(), 1);
}

#[test]
fn reports_undefined_sequences_and_starts_again() {
    let mut session = Session::new("");
    assert_eq!(
        session.press("C-x C-q"),
        [
            Outcome::Pending("C-x".to_owned()),
            Outcome::Undefined("C-x C-q".to_owned())
        ]
    );
    assert_eq!(
        session.press("C-M-q"),
        [Outcome::Undefined("C-M-q".to_owned())]
    );
    assert_eq!(session.press("a"), [Outcome::Ran(Command::SelfInsert('a'))]);
}

#[test]
fn hands_unknown_commands_to_the_caller() {
    let mut session = Session::new("");
    assert_eq!(
        session.press("C-x C-f"),
        [
            Outcome::Pending("C-x".to_owned()),
            Outcome::Other("find-file".to_owned())
        ]
    );
}

#[test]
fn joins_consecutive_kills() {
    let mut session = Session::new("ab\ncd\nef");
    session.press("C-k C-k C-k C-k");
    assert_eq!(session.text(), "ef");
    assert_eq!(session.ring.current(), Some("ab\ncd\n"));
    session.press("C-f C-k");
    assert_eq!(session.ring.len(), 2);
    assert_eq!(session.ring.current(), Some("f"));
    session.press("C-y");
    assert_eq!(session.text(), "ef");
}

#[test]
fn kills_and_yanks_the_region() {
    let mut session = Session::new("one two");
    assert_eq!(
        session.press("C-w"),
        [Outcome::Refused(Command::KillRegion)]
    );
    session.press("C-SPC C-f C-f C-f C-f C-w");
    assert_eq!(session.text(), "two");
    session.press("C-e C-y");
    assert_eq!(session.text(), "twoone ");
    assert_eq!(session.press("C-w"), [Outcome::Ran(Command::KillRegion)]);
    assert_eq!(session.text(), "two");
}

#[test]
fn pops_only_after_a_yank() {
    let mut session = Session::new("");
    session.ring.kill("old".to_owned());
    session.ring.kill("new".to_owned());
    assert_eq!(session.press("M-y"), [Outcome::Refused(Command::YankPop)]);
    session.press("C-y M-y");
    assert_eq!(session.text(), "old");
    session.press("M-y");
    assert_eq!(session.text(), "new");
    session.press("C-b M-y");
    assert_eq!(session.text(), "new");
}

#[test]
fn undoes_and_redoes() {
    let mut session = Session::new("");
    session.press("a C-e b");
    session.press("C-/");
    assert_eq!(session.text(), "a");
    session.press("C-?");
    assert_eq!(session.text(), "ab");
}

#[test]
fn moves_over_lines_and_the_buffer() {
    let mut session = Session::new("ab\ncd");
    session.press("C-n C-e");
    assert_eq!(session.buffer.point(), 5);
    session.press("C-p");
    assert_eq!(session.buffer.point(), 2);
    session.press("M-> C-b");
    assert_eq!(session.buffer.point(), 4);
    session.press("M-< C-d");
    assert_eq!(session.text(), "b\ncd");
    session.press("<right> <left> <down> <up> <end> <home> <delete> C-g");
    assert_eq!(session.text(), "\ncd");
    session.press("TAB");
}

#[test]
fn runs_a_command_by_its_name() {
    let mut session = Session::new("ab");
    let outcome =
        session
            .dispatcher
            .run_named("forward-char", &mut session.buffer, &mut session.ring);
    assert_eq!(outcome, Outcome::Ran(Command::ForwardChar));
    assert_eq!(session.buffer.point(), 1);
    let outcome = session
        .dispatcher
        .run_named("find-file", &mut session.buffer, &mut session.ring);
    assert_eq!(outcome, Outcome::Other("find-file".to_owned()));
}

#[test]
fn deactivates_the_mark_on_quit() {
    let mut session = Session::new("ab");
    session.press("C-SPC C-f");
    assert!(session.buffer.active());
    session.press("C-g");
    assert!(!session.buffer.active());
    assert_eq!(session.buffer.mark(), Some(0));
}

#[test]
fn refuses_edits_in_a_read_only_buffer() {
    let mut session = Session::new("ab");
    session.dispatcher.set_read_only(true);
    assert_eq!(
        session.press("x C-d C-f"),
        [
            Outcome::ReadOnly(Command::SelfInsert('x')),
            Outcome::ReadOnly(Command::DeleteChar),
            Outcome::Ran(Command::ForwardChar)
        ]
    );
    assert_eq!(session.text(), "ab");
    assert!(!session.dispatcher.waiting());
    session.press("C-x");
    assert!(session.dispatcher.waiting());
    session.dispatcher.set_read_only(false);
    session.press("C-g x");
    assert_eq!(session.text(), "axb");
}

#[test]
fn forgets_the_last_command_after_an_outside_change() {
    let mut session = Session::new("ab\ncd");
    session.press("C-k");
    session.dispatcher.forget();
    session.press("C-k");
    assert_eq!(session.ring.len(), 2);
}

#[test]
fn copies_the_region_and_marks_the_whole_buffer() {
    let mut session = Session::new("ab cd");
    assert_eq!(
        session.press("M-w"),
        [Outcome::Refused(Command::KillRingSave)]
    );
    assert_eq!(
        session.press("C-x h"),
        [
            Outcome::Pending("C-x".to_owned()),
            Outcome::Ran(Command::MarkWholeBuffer)
        ]
    );
    assert_eq!(session.buffer.point(), 0);
    assert_eq!(session.buffer.mark(), Some(5));
    assert_eq!(session.press("M-w"), [Outcome::Ran(Command::KillRingSave)]);
    assert!(!session.buffer.active());
    assert_eq!(session.text(), "ab cd");
    session.press("C-y");
    assert_eq!(session.text(), "ab cdab cd");
    session.dispatcher.set_read_only(true);
    session.press("C-x h");
    assert_eq!(session.press("M-w"), [Outcome::Ran(Command::KillRingSave)]);
}

#[test]
fn appends_a_copy_to_a_kill() {
    let mut session = Session::new("ab\ncd");
    session.press("C-x h C-k M-w");
    assert_eq!(session.text(), "\ncd");
    assert_eq!(session.ring.current(), Some("ab\ncd"));
}

#[test]
fn moves_over_and_kills_words() {
    let mut session = Session::new("foo bar baz");
    assert_eq!(session.press("M-f"), [Outcome::Ran(Command::ForwardWord)]);
    assert_eq!(session.press("M-b"), [Outcome::Ran(Command::BackwardWord)]);
    assert_eq!(
        session.press("M-b"),
        [Outcome::Refused(Command::BackwardWord)]
    );
    session.press("M-d M-d");
    assert_eq!(session.text(), " baz");
    assert_eq!(session.ring.current(), Some("foo bar"));
    session.press("C-e M-DEL");
    assert_eq!(session.text(), " ");
    session.press("C-y");
    session.press("M-DEL M-DEL");
    assert_eq!(session.ring.current(), Some(" baz"));
}

#[test]
fn undoes_typed_characters_in_groups_of_twenty() {
    let mut session = Session::new("");
    for _ in 0..25 {
        session.press("a");
    }
    session.press("C-/");
    assert_eq!(session.text(), "a".repeat(20));
    session.press("C-/");
    assert_eq!(session.text(), "");
}

#[test]
fn starts_a_new_undo_group_after_another_command() {
    let mut session = Session::new("");
    session.press("a b C-a C-e c");
    session.press("C-/");
    assert_eq!(session.text(), "ab");
    session.press("C-/");
    assert_eq!(session.text(), "");
}

#[test]
fn undoes_repeated_deletions_in_one_group() {
    let mut session = Session::new("abcdef");
    session.press("C-f C-f C-f C-f DEL DEL C-d C-d");
    assert_eq!(session.text(), "ab");
    session.press("C-/");
    assert_eq!(session.text(), "abef");
    session.press("C-/");
    assert_eq!(session.text(), "abcdef");
}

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
