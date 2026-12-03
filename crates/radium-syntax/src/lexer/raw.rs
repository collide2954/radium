use vstd::prelude::*;

use super::scan::next_is;
#[cfg(verus_only)]
use super::scan::starts_inside;

verus! {

fn closes_raw(bytes: &[u8], from: usize, dashes: usize, quote: u8) -> (result: bool)
    requires
        from <= bytes@.len() <= usize::MAX,
    ensures
        result ==> from + dashes < bytes@.len(),
{
    let mut count: usize = 0;
    while count < dashes
        invariant
            from + count <= bytes@.len() <= usize::MAX,
            count <= dashes,
        decreases dashes - count,
    {
        if !next_is(bytes, from + count, b'-') {
            return false;
        }
        count += 1;
    }
    next_is(bytes, from + dashes, quote)
}

fn closer(open: u8) -> Option<u8> {
    match open {
        b'(' => Some(b')'),
        b'[' => Some(b']'),
        b'{' => Some(b'}'),
        _ => None,
    }
}

pub fn scan_raw(bytes: &[u8], at: usize) -> (result: Option<(usize, bool)>)
    requires
        starts_inside(bytes@, at as int),
    ensures
        match result {
            Some((end, _)) => at < end <= bytes@.len(),
            None => true,
        },
{
    if !next_is(bytes, at + 1, b'"') && !next_is(bytes, at + 1, b'\'') {
        return None;
    }
    let quote = bytes[at + 1];
    let mut index = at + 2;
    while next_is(bytes, index, b'-')
        invariant
            at + 2 <= index <= bytes@.len() <= usize::MAX,
        decreases bytes@.len() - index,
    {
        index += 1;
    }
    if index >= bytes.len() {
        return None;
    }
    let dashes = index - (at + 2);
    let close = closer(bytes[index])?;
    let mut search = index + 1;
    while search < bytes.len()
        invariant
            at < search <= bytes@.len(),
        decreases bytes@.len() - search,
    {
        if bytes[search] == close && closes_raw(bytes, search + 1, dashes, quote) {
            return Some((search + 2 + dashes, true));
        }
        search += 1;
    }
    Some((bytes.len(), false))
}

}
