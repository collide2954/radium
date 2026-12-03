use vstd::prelude::*;

#[cfg(test)]
mod tests;

verus! {

pub open spec fn is_continuation(byte: u8) -> bool {
    0x80 <= byte && byte < 0xC0
}

pub open spec fn spec_char_width(lead: u8) -> int {
    if lead < 0x80 {
        1
    } else if 0xC2 <= lead && lead < 0xE0 {
        2
    } else if 0xE0 <= lead && lead < 0xF0 {
        3
    } else if 0xF0 <= lead && lead < 0xF5 {
        4
    } else {
        0
    }
}

pub open spec fn is_boundary(bytes: Seq<u8>, offset: int) -> bool {
    0 <= offset <= bytes.len() && (offset == 0 || offset == bytes.len() || !is_continuation(
        bytes[offset],
    ))
}

#[must_use]
pub fn char_width(lead: u8) -> (result: usize)
    ensures
        result == spec_char_width(lead),
{
    match lead {
        0x00..=0x7F => 1,
        0xC2..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF4 => 4,
        _ => 0,
    }
}

pub(crate) fn is_continuation_byte(byte: u8) -> (result: bool)
    ensures
        result == is_continuation(byte),
{
    matches!(byte, 0x80..=0xBF)
}

#[must_use]
pub fn is_char_boundary(bytes: &[u8], offset: usize) -> (result: bool)
    ensures
        result == is_boundary(bytes@, offset as int),
{
    if offset == 0 || offset == bytes.len() {
        true
    } else if offset > bytes.len() {
        false
    } else {
        !is_continuation_byte(bytes[offset])
    }
}

#[must_use]
pub fn next_boundary(bytes: &[u8], offset: usize) -> (result: usize)
    ensures
        offset >= bytes.len() ==> result == bytes.len(),
        offset < bytes.len() ==> offset < result <= bytes.len(),
        is_boundary(bytes@, result as int),
        forall|between: int|
            offset < between < result ==> !is_boundary(bytes@, between),
{
    if offset >= bytes.len() {
        return bytes.len();
    }
    let mut at = offset + 1;
    while at < bytes.len() && is_continuation_byte(bytes[at])
        invariant
            offset < at <= bytes.len(),
            forall|between: int| offset < between < at ==> !is_boundary(bytes@, between),
        decreases bytes.len() - at,
    {
        at += 1;
    }
    at
}

#[must_use]
pub fn previous_boundary(bytes: &[u8], offset: usize) -> (result: usize)
    ensures
        offset > bytes.len() ==> result == bytes.len(),
        offset == 0 ==> result == 0,
        0 < offset <= bytes.len() ==> result < offset,
        is_boundary(bytes@, result as int),
        forall|between: int|
            result < between < offset && offset <= bytes.len() ==> !is_boundary(bytes@, between),
{
    if offset > bytes.len() {
        return bytes.len();
    }
    if offset == 0 {
        return 0;
    }
    let mut at = offset - 1;
    while at > 0 && is_continuation_byte(bytes[at])
        invariant
            at < offset <= bytes.len(),
            forall|between: int| at < between < offset ==> !is_boundary(bytes@, between),
        decreases at,
    {
        at -= 1;
    }
    at
}

}
