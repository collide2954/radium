use super::Buffer;
use crate::kill_ring::KillRing;

fn text(buffer: &Buffer) -> String {
    buffer.document().rope().to_text()
}

fn at(text: &str, point: usize) -> Buffer {
    let mut buffer = Buffer::new("test", text);
    while buffer.point() < point {
        assert!(buffer.forward_char());
    }
    buffer
}

#[test]
fn starts_at_the_beginning_without_a_mark() {
    let buffer = Buffer::new("notes.R", "x <- 1\n");
    assert_eq!(buffer.name(), "notes.R");
    assert_eq!(buffer.point(), 0);
    assert_eq!(buffer.mark(), None);
    assert_eq!(text(&buffer), "x <- 1\n");
}

#[test]
fn moves_by_characters() {
    let mut buffer = Buffer::new("test", "aé😀b");
    let mut points = vec![buffer.point()];
    while buffer.forward_char() {
        points.push(buffer.point());
    }
    assert_eq!(points, [0, 1, 3, 7, 8]);
    let mut back = vec![buffer.point()];
    while buffer.backward_char() {
        back.push(buffer.point());
    }
    assert_eq!(back, [8, 7, 3, 1, 0]);
}

#[test]
fn moves_to_the_ends_of_lines() {
    let mut buffer = at("ab\ncd\n", 4);
    buffer.beginning_of_line();
    assert_eq!(buffer.point(), 3);
    buffer.end_of_line();
    assert_eq!(buffer.point(), 5);
    buffer.end_of_line();
    assert_eq!(buffer.point(), 5);
}

#[test]
fn moves_to_the_ends_of_the_buffer_and_sets_the_mark() {
    let mut buffer = at("ab\ncd", 1);
    buffer.end_of_buffer();
    assert_eq!((buffer.point(), buffer.mark()), (5, Some(1)));
    buffer.beginning_of_buffer();
    assert_eq!((buffer.point(), buffer.mark()), (0, Some(5)));
}

#[test]
fn keeps_the_goal_column_across_lines() {
    let mut buffer = at("abcd\nx\nabcd", 3);
    assert!(buffer.next_line());
    assert_eq!(buffer.point(), 6);
    assert!(buffer.next_line());
    assert_eq!(buffer.point(), 10);
    assert!(!buffer.next_line());
    assert_eq!(buffer.point(), 10);
    assert!(buffer.previous_line());
    assert_eq!(buffer.point(), 6);
    assert!(buffer.previous_line());
    assert_eq!(buffer.point(), 3);
    assert!(!buffer.previous_line());
}

#[test]
fn counts_the_goal_column_in_characters() {
    let mut buffer = at("éé\nabc", 4);
    assert!(buffer.next_line());
    assert_eq!(buffer.point(), 7);
}

#[test]
fn forgets_the_goal_column_after_other_commands() {
    let mut buffer = at("abcd\nx\nabcd", 3);
    assert!(buffer.next_line());
    assert!(buffer.backward_char());
    assert!(buffer.next_line());
    assert_eq!(buffer.point(), 7);
}

#[test]
fn inserts_at_the_point() {
    let mut buffer = at("ac", 1);
    assert_eq!(buffer.insert("b"), Ok(()));
    assert_eq!(text(&buffer), "abc");
    assert_eq!(buffer.point(), 2);
}

#[test]
fn moves_the_mark_with_the_text() {
    let mut buffer = at("abc", 2);
    buffer.set_mark();
    buffer.beginning_of_line();
    assert_eq!(buffer.insert("xy"), Ok(()));
    assert_eq!(buffer.mark(), Some(4));
    buffer.end_of_line();
    assert_eq!(buffer.insert("z"), Ok(()));
    assert_eq!(buffer.mark(), Some(4));
}

#[test]
fn deletes_whole_characters() {
    let mut buffer = at("aé😀", 1);
    assert!(buffer.delete_char());
    assert_eq!(text(&buffer), "a😀");
    assert!(buffer.forward_char());
    assert!(buffer.delete_backward_char());
    assert_eq!(text(&buffer), "a");
    assert_eq!(buffer.point(), 1);
    assert!(!buffer.delete_char());
    assert!(buffer.delete_backward_char());
    assert!(!buffer.delete_backward_char());
    assert_eq!(text(&buffer), "");
}

#[test]
fn gives_the_region_in_order() {
    let mut buffer = at("abcdef", 4);
    assert_eq!(buffer.region(), None);
    buffer.set_mark();
    buffer.beginning_of_line();
    let region = buffer.region().map(|span| (span.start(), span.end()));
    assert_eq!(region, Some((0, 4)));
    assert!(buffer.exchange_point_and_mark());
    assert_eq!((buffer.point(), buffer.mark()), (4, Some(0)));
}

#[test]
fn kills_the_region() {
    let mut buffer = at("abcdef", 1);
    assert_eq!(buffer.kill_region(), None);
    buffer.set_mark();
    assert!(buffer.forward_char());
    assert!(buffer.forward_char());
    assert!(buffer.forward_char());
    assert_eq!(buffer.kill_region().as_deref(), Some("bcd"));
    assert_eq!(text(&buffer), "aef");
    assert_eq!((buffer.point(), buffer.mark()), (1, Some(1)));
}

#[test]
fn kills_to_the_end_of_the_line_and_then_the_line_feed() {
    let mut buffer = Buffer::new("test", "ab\ncd");
    assert_eq!(buffer.kill_line().as_deref(), Some("ab"));
    assert_eq!(buffer.kill_line().as_deref(), Some("\n"));
    assert_eq!(buffer.kill_line().as_deref(), Some("cd"));
    assert_eq!(buffer.kill_line(), None);
    assert_eq!(text(&buffer), "");
}

#[test]
fn undoes_and_redoes_with_a_valid_point() {
    let mut buffer = at("ab", 2);
    assert_eq!(buffer.insert("é"), Ok(()));
    assert_eq!(buffer.point(), 4);
    assert!(buffer.undo());
    assert_eq!(text(&buffer), "ab");
    assert_eq!(buffer.point(), 2);
    assert!(!buffer.undo());
    assert!(buffer.redo());
    assert_eq!(text(&buffer), "abé");
    assert!(!buffer.redo());
}

#[test]
fn keeps_a_valid_mark_after_undo() {
    let mut buffer = at("a", 1);
    assert_eq!(buffer.insert("😀"), Ok(()));
    buffer.set_mark();
    assert!(buffer.undo());
    assert_eq!(buffer.mark(), Some(1));
}

#[test]
fn yanks_the_current_kill_and_marks_its_start() {
    let mut ring = KillRing::new();
    let mut buffer = at("ab", 1);
    assert!(!buffer.yank(&ring));
    ring.kill("xy".to_owned());
    assert!(buffer.yank(&ring));
    assert_eq!(text(&buffer), "axyb");
    assert_eq!((buffer.point(), buffer.mark()), (3, Some(1)));
}

#[test]
fn replaces_the_yank_with_an_older_kill() {
    let mut ring = KillRing::new();
    ring.kill("old".to_owned());
    ring.kill("new".to_owned());
    let mut buffer = Buffer::new("test", "");
    assert!(!buffer.yank_pop(&mut ring));
    assert!(buffer.yank(&ring));
    assert!(buffer.yank_pop(&mut ring));
    assert_eq!(text(&buffer), "old");
    assert_eq!((buffer.point(), buffer.mark()), (3, Some(0)));
    assert!(buffer.yank_pop(&mut ring));
    assert_eq!(text(&buffer), "new");
}

#[test]
fn takes_a_new_name_and_keeps_the_text() {
    let mut buffer = at("abc", 2);
    buffer.rename("b.R");
    assert_eq!(buffer.name(), "b.R");
    assert_eq!(text(&buffer), "abc");
    assert_eq!(buffer.point(), 2);
}

#[test]
fn goes_to_a_char_boundary_only() {
    let mut buffer = at("aé b", 0);
    assert!(buffer.goto(3));
    assert_eq!(buffer.point(), 3);
    assert!(!buffer.goto(2));
    assert!(!buffer.goto(9));
    assert_eq!(buffer.point(), 3);
    assert!(buffer.goto(5));
}

#[test]
fn keeps_the_mark_active_until_an_edit_or_a_quit() {
    let mut buffer = Buffer::new("t", "abc");
    assert!(!buffer.active());
    buffer.set_mark();
    assert!(buffer.active());
    assert!(buffer.forward_char());
    assert!(buffer.active());
    assert!(buffer.insert("x").is_ok());
    assert!(!buffer.active());
    assert!(buffer.exchange_point_and_mark());
    assert!(buffer.active());
    buffer.deactivate_mark();
    assert!(!buffer.active());
    assert_eq!(buffer.mark(), Some(2));
    buffer.set_mark();
    assert!(buffer.undo());
    assert!(!buffer.active());
}

#[test]
fn changes_a_span_in_one_edit() {
    let mut buffer = Buffer::new("t", "aé c");
    assert!(buffer.change(1, 3, "e"));
    assert_eq!(text(&buffer), "ae c");
    assert!(!buffer.change(3, 2, ""));
    assert!(!buffer.change(0, 9, ""));
    let mut accented = Buffer::new("t", "é");
    assert!(!accented.change(1, 2, ""));
    assert!(!accented.change(0, 1, ""));
    assert!(buffer.undo());
    assert_eq!(text(&buffer), "aé c");
}

#[test]
fn copies_the_region_and_keeps_the_text() {
    let mut buffer = at("one two", 4);
    assert_eq!(buffer.copy_region(), None);
    buffer.set_mark();
    assert!(buffer.goto(7));
    assert_eq!(buffer.copy_region().as_deref(), Some("two"));
    assert_eq!(text(&buffer), "one two");
    assert_eq!(buffer.point(), 7);
}

#[test]
fn marks_the_whole_buffer() {
    let mut buffer = at("ab\ncd", 2);
    buffer.mark_whole_buffer();
    assert_eq!(buffer.point(), 0);
    assert_eq!(buffer.mark(), Some(5));
    assert!(buffer.active());
}

#[test]
fn moves_over_words() {
    let mut buffer = at("x <- foo.bar(é1)", 0);
    let mut ends = Vec::new();
    while buffer.forward_word() {
        ends.push(buffer.point());
    }
    assert_eq!(ends, [1, 8, 12, 16, 17]);
    let mut starts = Vec::new();
    while buffer.backward_word() {
        starts.push(buffer.point());
    }
    assert_eq!(starts, [13, 9, 5, 0]);
}

#[test]
fn kills_words_on_each_side() {
    let mut buffer = at("foo bar", 4);
    assert_eq!(buffer.kill_word().as_deref(), Some("bar"));
    assert_eq!(buffer.kill_word(), None);
    assert_eq!(buffer.backward_kill_word().as_deref(), Some("foo "));
    assert_eq!(text(&buffer), "");
    assert_eq!(buffer.backward_kill_word(), None);
}

#[test]
fn undoes_joined_insertions_in_one_step() {
    let mut buffer = Buffer::new("test", "");
    assert!(buffer.insert("a").is_ok());
    assert!(!buffer.join_undo());
    assert!(buffer.insert("b").is_ok());
    assert!(buffer.join_undo());
    assert_eq!(buffer.point(), 2);
    assert!(buffer.undo());
    assert_eq!(text(&buffer), "");
}
