use vstd::prelude::*;

use vstd::string::StrSliceExecFns;

use crate::key::{KeyCode, NamedKey};

verus! {

fn spells(chars: &[char], start: usize, end: usize, word: &str) -> bool
    requires
        start <= end <= chars@.len(),
{
    let length = word.unicode_len();
    if end - start != length {
        return false;
    }
    let mut index = 0;
    while index < length
        invariant
            index <= length,
            length == word@.len(),
            start + length == end <= chars@.len(),
        decreases length - index,
    {
        if chars[start + index] != word.get_char(index) {
            return false;
        }
        index += 1;
    }
    true
}

pub fn name_of(key: NamedKey) -> &'static str {
    match key {
        NamedKey::Return => "RET",
        NamedKey::Tab => "TAB",
        NamedKey::Escape => "ESC",
        NamedKey::Space => "SPC",
        NamedKey::Backspace => "DEL",
        NamedKey::Delete => "<delete>",
        NamedKey::Insert => "<insert>",
        NamedKey::Left => "<left>",
        NamedKey::Right => "<right>",
        NamedKey::Up => "<up>",
        NamedKey::Down => "<down>",
        NamedKey::Home => "<home>",
        NamedKey::End => "<end>",
        NamedKey::PageUp => "<prior>",
        NamedKey::PageDown => "<next>",
    }
}

pub fn digit(value: u8) -> char {
    match value {
        0 => '0',
        1 => '1',
        2 => '2',
        3 => '3',
        4 => '4',
        5 => '5',
        6 => '6',
        7 => '7',
        8 => '8',
        _ => '9',
    }
}

fn digit_value(letter: char) -> (result: Option<u8>)
    ensures
        match result {
            Some(value) => value <= 9,
            None => true,
        },
{
    match letter {
        '0' => Some(0),
        '1' => Some(1),
        '2' => Some(2),
        '3' => Some(3),
        '4' => Some(4),
        '5' => Some(5),
        '6' => Some(6),
        '7' => Some(7),
        '8' => Some(8),
        '9' => Some(9),
        _ => None,
    }
}

fn function_number(chars: &[char], start: usize, end: usize) -> Option<u8>
    requires
        start <= end <= chars@.len(),
{
    if end - start < 4 || end - start > 5 || chars[start] != '<' || chars[start + 1] != 'f'
        || chars[end - 1] != '>' || chars[start + 2] == '0' {
        return None;
    }
    let mut number: u8 = 0;
    let mut index = start + 2;
    while index < end - 1
        invariant
            start + 2 <= index <= end - 1,
            end <= chars@.len(),
            end - start <= 5,
            index == start + 2 ==> number == 0,
            index == start + 3 ==> number <= 9,
            index == start + 4 ==> number <= 99,
        decreases end - 1 - index,
    {
        number = number * 10 + digit_value(chars[index])?;
        index += 1;
    }
    if (1..=24).contains(&number) {
        Some(number)
    } else {
        None
    }
}

pub fn code_of(chars: &[char], start: usize, end: usize) -> Option<KeyCode>
    requires
        start < end <= chars@.len(),
{
    if end - start == 1 {
        return Some(KeyCode::Char(chars[start]));
    }
    let mut index = 0;
    while index < NamedKey::ALL.len()
        invariant
            start < end <= chars@.len(),
        decreases NamedKey::ALL.len() - index,
    {
        let named = NamedKey::ALL[index];
        if spells(chars, start, end, name_of(named)) {
            return Some(KeyCode::Named(named));
        }
        index += 1;
    }
    Some(KeyCode::Function(function_number(chars, start, end)?))
}

}
