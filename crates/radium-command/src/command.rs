use vstd::prelude::*;

#[cfg(test)]
mod tests;

verus! {

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    ForwardChar,
    BackwardChar,
    NextLine,
    PreviousLine,
    MoveBeginningOfLine,
    MoveEndOfLine,
    BeginningOfBuffer,
    EndOfBuffer,
    DeleteChar,
    DeleteBackwardChar,
    Newline,
    SetMarkCommand,
    ExchangePointAndMark,
    KillRegion,
    KillLine,
    Yank,
    YankPop,
    Undo,
    UndoRedo,
    KeyboardQuit,
    KillRingSave,
    MarkWholeBuffer,
    ForwardWord,
    BackwardWord,
    KillWord,
    BackwardKillWord,
    BackToIndentation,
    DeleteHorizontalSpace,
    JustOneSpace,
    OpenLine,
    DeleteIndentation,
    TransposeChars,
    ForwardParagraph,
    BackwardParagraph,
    SelfInsert(char),
}

impl Command {
    #[must_use]
    pub fn is_kill(self) -> bool {
        matches!(
            self,
            Command::KillRegion | Command::KillLine | Command::KillWord | Command::BackwardKillWord
        )
    }

    #[must_use]
    pub fn is_yank(self) -> bool {
        matches!(self, Command::Yank | Command::YankPop)
    }

    #[must_use]
    pub fn edits(self) -> bool {
        matches!(
            self,
            Command::DeleteChar | Command::DeleteBackwardChar | Command::Newline | Command::KillRegion
                | Command::KillLine | Command::Yank | Command::YankPop | Command::Undo
                | Command::UndoRedo | Command::KillWord | Command::BackwardKillWord
                | Command::DeleteHorizontalSpace | Command::JustOneSpace | Command::OpenLine
                | Command::DeleteIndentation | Command::TransposeChars
                | Command::SelfInsert(_)
        )
    }
}

fn motion_named(name: &[u8]) -> Option<Command> {
    if name == b"forward-char".as_slice() {
        Some(Command::ForwardChar)
    } else if name == b"backward-char".as_slice() {
        Some(Command::BackwardChar)
    } else if name == b"next-line".as_slice() {
        Some(Command::NextLine)
    } else if name == b"previous-line".as_slice() {
        Some(Command::PreviousLine)
    } else if name == b"move-beginning-of-line".as_slice() {
        Some(Command::MoveBeginningOfLine)
    } else if name == b"move-end-of-line".as_slice() {
        Some(Command::MoveEndOfLine)
    } else if name == b"beginning-of-buffer".as_slice() {
        Some(Command::BeginningOfBuffer)
    } else if name == b"end-of-buffer".as_slice() {
        Some(Command::EndOfBuffer)
    } else if name == b"set-mark-command".as_slice() {
        Some(Command::SetMarkCommand)
    } else if name == b"exchange-point-and-mark".as_slice() {
        Some(Command::ExchangePointAndMark)
    } else if name == b"keyboard-quit".as_slice() {
        Some(Command::KeyboardQuit)
    } else if name == b"mark-whole-buffer".as_slice() {
        Some(Command::MarkWholeBuffer)
    } else if name == b"forward-word".as_slice() {
        Some(Command::ForwardWord)
    } else if name == b"backward-word".as_slice() {
        Some(Command::BackwardWord)
    } else if name == b"back-to-indentation".as_slice() {
        Some(Command::BackToIndentation)
    } else if name == b"forward-paragraph".as_slice() {
        Some(Command::ForwardParagraph)
    } else if name == b"backward-paragraph".as_slice() {
        Some(Command::BackwardParagraph)
    } else {
        None
    }
}

fn edit_named(name: &[u8]) -> Option<Command> {
    if name == b"delete-char".as_slice() {
        Some(Command::DeleteChar)
    } else if name == b"delete-backward-char".as_slice() {
        Some(Command::DeleteBackwardChar)
    } else if name == b"newline".as_slice() {
        Some(Command::Newline)
    } else if name == b"kill-region".as_slice() {
        Some(Command::KillRegion)
    } else if name == b"kill-line".as_slice() {
        Some(Command::KillLine)
    } else if name == b"yank".as_slice() {
        Some(Command::Yank)
    } else if name == b"yank-pop".as_slice() {
        Some(Command::YankPop)
    } else if name == b"undo".as_slice() {
        Some(Command::Undo)
    } else if name == b"undo-redo".as_slice() {
        Some(Command::UndoRedo)
    } else if name == b"kill-ring-save".as_slice() {
        Some(Command::KillRingSave)
    } else if name == b"kill-word".as_slice() {
        Some(Command::KillWord)
    } else if name == b"backward-kill-word".as_slice() {
        Some(Command::BackwardKillWord)
    } else if name == b"delete-horizontal-space".as_slice() {
        Some(Command::DeleteHorizontalSpace)
    } else if name == b"just-one-space".as_slice() {
        Some(Command::JustOneSpace)
    } else if name == b"open-line".as_slice() {
        Some(Command::OpenLine)
    } else if name == b"delete-indentation".as_slice() {
        Some(Command::DeleteIndentation)
    } else if name == b"transpose-chars".as_slice() {
        Some(Command::TransposeChars)
    } else {
        None
    }
}

pub const COMMAND_NAMES: [&str; 34] = [
    "forward-char",
    "backward-char",
    "next-line",
    "previous-line",
    "move-beginning-of-line",
    "move-end-of-line",
    "beginning-of-buffer",
    "end-of-buffer",
    "set-mark-command",
    "exchange-point-and-mark",
    "keyboard-quit",
    "delete-char",
    "delete-backward-char",
    "newline",
    "kill-region",
    "kill-line",
    "yank",
    "yank-pop",
    "undo",
    "undo-redo",
    "kill-ring-save",
    "mark-whole-buffer",
    "forward-word",
    "backward-word",
    "kill-word",
    "backward-kill-word",
    "back-to-indentation",
    "delete-horizontal-space",
    "just-one-space",
    "open-line",
    "delete-indentation",
    "transpose-chars",
    "forward-paragraph",
    "backward-paragraph",
];

#[must_use]
pub fn command_named(name: &str) -> Option<Command> {
    let bytes = name.as_bytes();
    match motion_named(bytes) {
        Some(command) => Some(command),
        None => edit_named(bytes),
    }
}

}
