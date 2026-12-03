use vstd::prelude::*;

verus! {

pub open spec fn fold(byte: u8) -> u8 {
    if b'A' <= byte <= b'Z' {
        (byte + 32) as u8
    } else {
        byte
    }
}

pub open spec fn same(left: u8, right: u8, insensitive: bool) -> bool {
    if insensitive {
        fold(left) == fold(right)
    } else {
        left == right
    }
}

pub open spec fn occurs_at(text: Seq<u8>, part: Seq<u8>, insensitive: bool, at: int) -> bool {
    &&& 0 <= at
    &&& at + part.len() <= text.len()
    &&& forall|index: int| 0 <= index < part.len() ==> same(#[trigger] text[at + index], part[index], insensitive)
}

pub open spec fn occurs(text: Seq<u8>, part: Seq<u8>, insensitive: bool) -> bool {
    exists|at: int| occurs_at(text, part, insensitive, at)
}

#[allow(clippy::manual_is_ascii_check, reason = "vstd specifies is_ascii_uppercase only for char")]
pub(super) fn is_upper_byte(byte: u8) -> (result: bool)
    ensures
        result == (b'A' <= byte <= b'Z'),
{
    matches!(byte, b'A'..=b'Z')
}

fn fold_byte(byte: u8) -> (result: u8)
    ensures
        result == fold(byte),
{
    if is_upper_byte(byte) {
        byte + 32
    } else {
        byte
    }
}

fn same_byte(left: u8, right: u8, insensitive: bool) -> (result: bool)
    ensures
        result == same(left, right, insensitive),
{
    if insensitive {
        fold_byte(left) == fold_byte(right)
    } else {
        left == right
    }
}

fn occurs_here(text: &[u8], part: &[u8], insensitive: bool, at: usize) -> (result: bool)
    requires
        at + part@.len() <= text@.len() <= usize::MAX,
    ensures
        result == occurs_at(text@, part@, insensitive, at as int),
{
    let mut index = 0;
    while index < part.len()
        invariant
            index <= part@.len(),
            text@.len() <= usize::MAX,
            at + part@.len() <= text@.len(),
            forall|done: int| 0 <= done < index ==> same(#[trigger] text@[at + done], part@[done], insensitive),
        decreases part@.len() - index,
    {
        if !same_byte(text[at + index], part[index], insensitive) {
            return false;
        }
        index += 1;
    }
    true
}

pub(super) fn find(text: &[u8], part: &[u8], insensitive: bool) -> (result: bool)
    ensures
        result == occurs(text@, part@, insensitive),
{
    if part.len() > text.len() {
        return false;
    }
    let last = text.len() - part.len();
    let mut at = 0;
    loop
        invariant
            at <= last,
            last + part@.len() == text@.len() <= usize::MAX,
            forall|before: int| 0 <= before < at ==> !occurs_at(text@, part@, insensitive, before),
        decreases last - at,
    {
        if occurs_here(text, part, insensitive, at) {
            return true;
        }
        if at == last {
            return false;
        }
        at += 1;
    }
}

}
