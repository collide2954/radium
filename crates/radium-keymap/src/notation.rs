use vstd::prelude::*;

use vstd::string::StrSliceExecFns;

use crate::key::{Key, KeyCode, Modifiers};

mod words;

#[cfg(test)]
mod tests;

verus! {

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NotationError {
    Empty,
    UnknownKey,
}

fn chars_of(text: &str) -> (result: Vec<char>)
    ensures
        result@ == text@,
{
    let length = text.unicode_len();
    let mut result: Vec<char> = Vec::with_capacity(length);
    let mut index = 0;
    while index < length
        invariant
            index <= length,
            length == text@.len(),
            result@ == text@.take(index as int),
        decreases length - index,
    {
        proof {
            assert(text@.take(index + 1) =~= text@.take(index as int).push(text@[index as int]));
        }
        result.push(text.get_char(index));
        index += 1;
    }
    proof {
        assert(text@.take(length as int) =~= text@);
    }
    result
}

fn modifier_of(letter: char) -> Option<Modifiers> {
    match letter {
        'C' => Some(Modifiers::CONTROL),
        'M' => Some(Modifiers::META),
        'S' => Some(Modifiers::SHIFT),
        's' => Some(Modifiers::SUPER),
        _ => None,
    }
}

fn read_key(chars: &[char], start: usize, end: usize) -> Result<Key, NotationError>
    requires
        start < end <= chars@.len(),
{
    let mut modifiers = Modifiers::NONE;
    let mut at = start;
    while end - at > 2 && chars[at + 1] == '-'
        invariant
            start <= at < end <= chars@.len(),
        decreases end - at,
    {
        let Some(modifier) = modifier_of(chars[at]) else {
            return Err(NotationError::UnknownKey);
        };
        modifiers = modifiers.with(modifier);
        at += 2;
    }
    match words::code_of(chars, at, end) {
        Some(code) => Ok(Key::new(modifiers, code)),
        None => Err(NotationError::UnknownKey),
    }
}

pub fn read(text: &str) -> Result<Vec<Key>, NotationError> {
    let chars = chars_of(text);
    let mut keys: Vec<Key> = Vec::new();
    let mut index = 0;
    while index < chars.len()
        invariant
            index <= chars@.len(),
        decreases chars@.len() - index,
    {
        if chars[index] == ' ' {
            index += 1;
        } else {
            let mut end = index + 1;
            while end < chars.len() && chars[end] != ' '
                invariant
                    index < end <= chars@.len(),
                decreases chars@.len() - end,
            {
                end += 1;
            }
            keys.push(read_key(chars.as_slice(), index, end)?);
            index = end;
        }
    }
    if keys.is_empty() {
        return Err(NotationError::Empty);
    }
    Ok(keys)
}

fn write_key(text: &mut String, key: Key) {
    let modifiers = key.modifiers();
    if modifiers.control {
        text.push_str("C-");
    }
    if modifiers.meta {
        text.push_str("M-");
    }
    if modifiers.shift {
        text.push_str("S-");
    }
    if modifiers.super_key {
        text.push_str("s-");
    }
    match key.code() {
        KeyCode::Char(' ') => text.push_str("SPC"),
        KeyCode::Char(letter) => text.push(letter),
        KeyCode::Named(named) => text.push_str(words::name_of(named)),
        KeyCode::Function(number) => {
            text.push_str("<f");
            if number >= 10 {
                text.push(words::digit(number / 10 % 10));
            }
            text.push(words::digit(number % 10));
            text.push('>');
        },
    }
}

#[must_use]
pub fn describe(keys: &[Key]) -> String {
    let mut text = String::new();
    let mut index = 0;
    while index < keys.len()
        decreases keys@.len() - index,
    {
        if index > 0 {
            text.push(' ');
        }
        write_key(&mut text, keys[index]);
        index += 1;
    }
    text
}

}
