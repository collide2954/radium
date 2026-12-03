use vstd::prelude::*;

#[cfg(verus_only)]
use super::proof::cut;

use super::{BlockKind, Language};

verus! {

#[derive(Clone, Copy)]
pub struct Fence {
    pub byte: u8,
    pub count: usize,
    pub kind: BlockKind,
}

pub fn line_end(bytes: &[u8], at: usize) -> (result: usize)
    requires
        at < bytes@.len(),
    ensures
        at < result <= bytes@.len(),
        cut(bytes@, result as int),
{
    let mut index = at;
    while index < bytes.len() && bytes[index] != b'\n'
        invariant
            at <= index <= bytes@.len(),
        decreases bytes@.len() - index,
    {
        index += 1;
    }
    if index < bytes.len() {
        index + 1
    } else {
        index
    }
}

fn run(bytes: &[u8], from: usize, end: usize, byte: u8) -> (result: usize)
    requires
        from <= end <= bytes@.len(),
    ensures
        from <= result <= end,
{
    let mut index = from;
    while index < end && bytes[index] == byte
        invariant
            from <= index <= end,
            end <= bytes@.len(),
        decreases end - index,
    {
        index += 1;
    }
    index
}

fn is_name_byte(byte: u8) -> bool {
    matches!(byte, b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_')
}

fn name_end(bytes: &[u8], from: usize, end: usize) -> (result: usize)
    requires
        from <= end <= bytes@.len(),
    ensures
        from <= result <= end,
{
    let mut index = from;
    while index < end && is_name_byte(bytes[index])
        invariant
            from <= index <= end,
            end <= bytes@.len(),
        decreases end - index,
    {
        index += 1;
    }
    index
}

fn after_indent(bytes: &[u8], start: usize, end: usize) -> (result: Option<usize>)
    requires
        start <= end <= bytes@.len(),
    ensures
        match result {
            Some(first) => start <= first <= end,
            None => true,
        },
{
    let first = run(bytes, start, end, b' ');
    if first - start > 3 {
        None
    } else {
        Some(first)
    }
}

fn only_blank(bytes: &[u8], from: usize, end: usize) -> bool
    requires
        from <= end <= bytes@.len(),
{
    let mut index = from;
    while index < end
        invariant
            from <= index <= end,
            end <= bytes@.len(),
        decreases end - index,
    {
        if !matches!(bytes[index], b' ' | b'\t' | b'\r' | b'\n') {
            return false;
        }
        index += 1;
    }
    true
}

fn info_kind(bytes: &[u8], from: usize, end: usize) -> BlockKind
    requires
        from <= end <= bytes@.len(),
{
    let start = run(bytes, from, end, b' ');
    let open = run(bytes, start, end, b'{');
    let dot = open < end && bytes[open] == b'.';
    let name = if dot {
        open + 1
    } else {
        open
    };
    let stop = name_end(bytes, name, end);
    let language = if stop - name == 1 && (bytes[name] == b'r' || bytes[name] == b'R') {
        Language::R
    } else {
        Language::Other
    };
    if open - start == 1 && !dot && stop > name {
        BlockKind::Cell(language)
    } else {
        BlockKind::Code(language)
    }
}

pub fn opening(bytes: &[u8], start: usize, end: usize) -> Option<Fence>
    requires
        start <= end <= bytes@.len(),
{
    let first = after_indent(bytes, start, end)?;
    if first >= end {
        return None;
    }
    let byte = bytes[first];
    if byte != b'`' && byte != b'~' {
        return None;
    }
    let stop = run(bytes, first, end, byte);
    if stop - first < 3 || byte == b'`' && has_byte(bytes, stop, end, b'`') {
        return None;
    }
    Some(Fence { byte, count: stop - first, kind: info_kind(bytes, stop, end) })
}

fn has_byte(bytes: &[u8], from: usize, end: usize, byte: u8) -> bool
    requires
        from <= end <= bytes@.len(),
{
    let mut index = from;
    while index < end
        invariant
            from <= index <= end,
            end <= bytes@.len(),
        decreases end - index,
    {
        if bytes[index] == byte {
            return true;
        }
        index += 1;
    }
    false
}

pub fn closing(bytes: &[u8], start: usize, end: usize, fence: Fence) -> bool
    requires
        start <= end <= bytes@.len(),
{
    let Some(first) = after_indent(bytes, start, end) else {
        return false;
    };
    let stop = run(bytes, first, end, fence.byte);
    stop - first >= fence.count && only_blank(bytes, stop, end)
}

}
