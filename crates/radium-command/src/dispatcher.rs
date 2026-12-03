use vstd::prelude::*;

use crate::command::{Command, command_named};
use radium_buffer::buffer::Buffer;
use radium_buffer::kill_ring::KillRing;
use radium_keymap::key::{Key, KeyCode, NamedKey};
use radium_keymap::keymap::{Keymap, Lookup};
use radium_keymap::notation::describe;

#[cfg(test)]
mod tests;

verus! {

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Outcome {
    Ran(Command),
    Refused(Command),
    ReadOnly(Command),
    Pending(String),
    Undefined(String),
    Other(String),
}

pub const JOIN_LIMIT: usize = 20;

pub struct Dispatcher {
    pending: Vec<Key>,
    last: Option<Command>,
    read_only: bool,
    joined: usize,
}

impl Default for Dispatcher {
    fn default() -> Self {
        Dispatcher::new()
    }
}

#[must_use]
pub fn inserted_char(key: Key) -> Option<char> {
    let modifiers = key.modifiers();
    if modifiers.control || modifiers.meta || modifiers.shift || modifiers.super_key {
        return None;
    }
    match key.code() {
        KeyCode::Char(letter) => Some(letter),
        KeyCode::Named(NamedKey::Space) => Some(' '),
        _ => None,
    }
}

fn keep_kill(killed: Option<String>, before: bool, last: Option<Command>, ring: &mut KillRing) -> bool {
    let Some(text) = killed else {
        return false;
    };
    let joined = match last {
        Some(command) => command.is_kill(),
        None => false,
    };
    if joined && before {
        ring.prepend(text.as_str());
    } else if joined {
        ring.append(text.as_str());
    } else {
        ring.kill(text);
    }
    true
}

fn move_point(command: Command, buffer: &mut Buffer) -> bool {
    match command {
        Command::ForwardChar => buffer.forward_char(),
        Command::BackwardChar => buffer.backward_char(),
        Command::NextLine => buffer.next_line(),
        Command::PreviousLine => buffer.previous_line(),
        Command::MoveBeginningOfLine => {
            buffer.beginning_of_line();
            true
        },
        Command::MoveEndOfLine => {
            buffer.end_of_line();
            true
        },
        Command::BeginningOfBuffer => {
            buffer.beginning_of_buffer();
            true
        },
        Command::EndOfBuffer => {
            buffer.end_of_buffer();
            true
        },
        Command::SetMarkCommand => {
            buffer.set_mark();
            true
        },
        Command::ExchangePointAndMark => buffer.exchange_point_and_mark(),
        Command::KeyboardQuit => {
            buffer.deactivate_mark();
            true
        },
        Command::ForwardWord => buffer.forward_word(),
        Command::BackwardWord => buffer.backward_word(),
        Command::MarkWholeBuffer => {
            buffer.mark_whole_buffer();
            true
        },
        Command::BackToIndentation => {
            buffer.back_to_indentation();
            true
        },
        Command::ForwardParagraph => {
            buffer.forward_paragraph();
            true
        },
        Command::BackwardParagraph => {
            buffer.backward_paragraph();
            true
        },
        _ => true,
    }
}

fn act(command: Command, last: Option<Command>, buffer: &mut Buffer, ring: &mut KillRing) -> bool {
    match command {
        Command::DeleteChar => buffer.delete_char(),
        Command::DeleteBackwardChar => buffer.delete_backward_char(),
        Command::Newline => buffer.insert("\n").is_ok(),
        Command::KillRegion => keep_kill(buffer.kill_region(), false, last, ring),
        Command::KillLine => keep_kill(buffer.kill_line(), false, last, ring),
        Command::KillWord => keep_kill(buffer.kill_word(), false, last, ring),
        Command::BackwardKillWord => keep_kill(buffer.backward_kill_word(), true, last, ring),
        Command::KillRingSave => {
            let copied = keep_kill(buffer.copy_region(), false, last, ring);
            buffer.deactivate_mark();
            copied
        },
        Command::Yank => buffer.yank(ring),
        Command::YankPop => {
            let after_yank = match last {
                Some(previous) => previous.is_yank(),
                None => false,
            };
            after_yank && buffer.yank_pop(ring)
        },
        Command::Undo => buffer.undo(),
        Command::UndoRedo => buffer.redo(),
        Command::DeleteHorizontalSpace => buffer.delete_horizontal_space(),
        Command::JustOneSpace => buffer.just_one_space(),
        Command::OpenLine => buffer.open_line(),
        Command::DeleteIndentation => buffer.delete_indentation(),
        Command::TransposeChars => buffer.transpose_chars(),
        Command::SelfInsert(letter) => {
            let mut text = String::new();
            text.push(letter);
            buffer.insert(text.as_str()).is_ok()
        },
        _ => move_point(command, buffer),
    }
}

fn same_group(command: Command, last: Option<Command>) -> bool {
    let Some(previous) = last else {
        return false;
    };
    match command {
        Command::SelfInsert(_) => matches!(previous, Command::SelfInsert(_)),
        Command::DeleteChar => matches!(previous, Command::DeleteChar),
        Command::DeleteBackwardChar => matches!(previous, Command::DeleteBackwardChar),
        _ => false,
    }
}

fn joined_after(command: Command, last: Option<Command>, joined: usize, buffer: &mut Buffer) -> usize {
    let groups = matches!(
        command,
        Command::SelfInsert(_) | Command::DeleteChar | Command::DeleteBackwardChar
    );
    if !groups {
        0
    } else if same_group(command, last) && joined < JOIN_LIMIT && buffer.join_undo() {
        joined + 1
    } else {
        1
    }
}

impl Dispatcher {
    #[must_use]
    pub fn new() -> Dispatcher {
        Dispatcher { pending: Vec::new(), last: None, read_only: false, joined: 0 }
    }

    pub fn set_read_only(&mut self, read_only: bool) {
        self.read_only = read_only;
    }

    pub fn forget(&mut self) {
        self.pending.clear();
        self.last = None;
    }

    pub fn keep_window_kill(&mut self, killed: Option<String>, ring: &mut KillRing) -> bool {
        let kept = keep_kill(killed, false, self.last, ring);
        self.last = if kept {
            Some(Command::KillRegion)
        } else {
            None
        };
        kept
    }

    #[must_use]
    pub fn waiting(&self) -> bool {
        !self.pending.is_empty()
    }

    fn run(&mut self, command: Command, buffer: &mut Buffer, ring: &mut KillRing) -> Outcome {
        if self.read_only && command.edits() {
            self.last = None;
            return Outcome::ReadOnly(command);
        }
        let done = act(command, self.last, buffer, ring);
        self.joined = if done {
            joined_after(command, self.last, self.joined, buffer)
        } else {
            0
        };
        self.last = Some(command);
        if done {
            Outcome::Ran(command)
        } else {
            Outcome::Refused(command)
        }
    }

    pub fn run_named(&mut self, name: &str, buffer: &mut Buffer, ring: &mut KillRing) -> Outcome {
        self.pending.clear();
        if let Some(command) = command_named(name) {
            self.run(command, buffer, ring)
        } else {
            Outcome::Other(name.to_owned())
        }
    }

    pub fn press(
        &mut self,
        key: Key,
        keymap: &Keymap,
        buffer: &mut Buffer,
        ring: &mut KillRing,
    ) -> Outcome {
        self.pending.push(key);
        match keymap.lookup(self.pending.as_slice()) {
            Lookup::Prefix => Outcome::Pending(describe(self.pending.as_slice())),
            Lookup::Command(name) => {
                self.pending.clear();
                if let Some(command) = command_named(name.as_str()) {
                    self.run(command, buffer, ring)
                } else {
                    Outcome::Other(name)
                }
            },
            Lookup::Unbound => {
                let single = self.pending.len() == 1;
                let text = describe(self.pending.as_slice());
                self.pending.clear();
                match inserted_char(key) {
                    Some(letter) if single => self.run(Command::SelfInsert(letter), buffer, ring),
                    _ => {
                        self.last = None;
                        Outcome::Undefined(text)
                    },
                }
            },
        }
    }
}

}
