use super::{Command, command_named};

#[test]
fn finds_commands_by_name() {
    let names = [
        ("forward-char", Command::ForwardChar),
        ("backward-char", Command::BackwardChar),
        ("next-line", Command::NextLine),
        ("previous-line", Command::PreviousLine),
        ("move-beginning-of-line", Command::MoveBeginningOfLine),
        ("move-end-of-line", Command::MoveEndOfLine),
        ("beginning-of-buffer", Command::BeginningOfBuffer),
        ("end-of-buffer", Command::EndOfBuffer),
        ("set-mark-command", Command::SetMarkCommand),
        ("exchange-point-and-mark", Command::ExchangePointAndMark),
        ("keyboard-quit", Command::KeyboardQuit),
        ("delete-char", Command::DeleteChar),
        ("delete-backward-char", Command::DeleteBackwardChar),
        ("newline", Command::Newline),
        ("kill-region", Command::KillRegion),
        ("kill-line", Command::KillLine),
        ("yank", Command::Yank),
        ("yank-pop", Command::YankPop),
        ("undo", Command::Undo),
        ("undo-redo", Command::UndoRedo),
        ("kill-ring-save", Command::KillRingSave),
        ("mark-whole-buffer", Command::MarkWholeBuffer),
        ("forward-word", Command::ForwardWord),
        ("backward-word", Command::BackwardWord),
        ("kill-word", Command::KillWord),
        ("backward-kill-word", Command::BackwardKillWord),
        ("back-to-indentation", Command::BackToIndentation),
        ("delete-horizontal-space", Command::DeleteHorizontalSpace),
        ("just-one-space", Command::JustOneSpace),
        ("open-line", Command::OpenLine),
        ("delete-indentation", Command::DeleteIndentation),
        ("transpose-chars", Command::TransposeChars),
        ("forward-paragraph", Command::ForwardParagraph),
        ("backward-paragraph", Command::BackwardParagraph),
    ];
    for (name, command) in names {
        assert_eq!(command_named(name), Some(command), "{name}");
    }
    assert_eq!(command_named("find-file"), None);
}

#[test]
fn groups_kills_and_yanks() {
    assert!(Command::KillLine.is_kill());
    assert!(Command::KillRegion.is_kill());
    assert!(!Command::Yank.is_kill());
    assert!(Command::Yank.is_yank());
    assert!(Command::YankPop.is_yank());
    assert!(!Command::Undo.is_yank());
    assert!(!Command::KillRingSave.is_kill());
    assert!(Command::KillWord.is_kill());
    assert!(Command::BackwardKillWord.is_kill());
    assert!(Command::BackwardKillWord.edits());
    assert!(!Command::ForwardWord.edits());
    assert!(!Command::KillRingSave.edits());
    assert!(!Command::MarkWholeBuffer.edits());
    assert!(!Command::BackToIndentation.edits());
    assert!(Command::DeleteHorizontalSpace.edits());
    assert!(Command::JustOneSpace.edits());
    assert!(Command::OpenLine.edits());
    assert!(Command::DeleteIndentation.edits());
    assert!(Command::TransposeChars.edits());
    assert!(!Command::ForwardParagraph.edits());
}

#[test]
fn knows_each_listed_name() {
    for name in super::COMMAND_NAMES {
        assert!(super::command_named(name).is_some(), "{name}");
    }
    let mut sorted = super::COMMAND_NAMES.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), super::COMMAND_NAMES.len());
}
