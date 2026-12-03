use vstd::prelude::*;

use crate::matching::occurs_here;

#[cfg(verus_only)]
use crate::matching::occurs_at;

#[cfg(test)]
mod tests;

verus! {

#[must_use]
pub fn find_forward(text: &[u8], part: &[u8], insensitive: bool, from: usize) -> (result: Option<usize>)
    ensures
        match result {
            Some(at) => {
                &&& from <= at
                &&& at + part@.len() <= usize::MAX
                &&& occurs_at(text@, part@, insensitive, at as int)
                &&& forall|before: int| from <= before < at ==> !occurs_at(text@, part@, insensitive, before)
            },
            None => forall|at: int| from <= at ==> !occurs_at(text@, part@, insensitive, at),
        },
{
    if part.len() > text.len() {
        return None;
    }
    let last = text.len() - part.len();
    if from > last {
        return None;
    }
    let mut at = from;
    loop
        invariant
            from <= at <= last,
            last + part@.len() == text@.len() <= usize::MAX,
            forall|before: int| from <= before < at ==> !occurs_at(text@, part@, insensitive, before),
        decreases last - at,
    {
        if occurs_here(text, part, insensitive, at) {
            return Some(at);
        }
        if at == last {
            return None;
        }
        at += 1;
    }
}

#[must_use]
pub fn find_backward(text: &[u8], part: &[u8], insensitive: bool, limit: usize) -> (result: Option<usize>)
    ensures
        match result {
            Some(at) => {
                &&& at + part@.len() <= limit
                &&& occurs_at(text@, part@, insensitive, at as int)
                &&& forall|after: int| at < after && after + part@.len() <= limit ==> !occurs_at(text@, part@, insensitive, after)
            },
            None => forall|at: int| at + part@.len() <= limit ==> !occurs_at(text@, part@, insensitive, at),
        },
{
    let end = if limit < text.len() { limit } else { text.len() };
    if part.len() > end {
        return None;
    }
    let mut at = end - part.len();
    loop
        invariant
            at + part@.len() <= end,
            end <= text@.len() <= usize::MAX,
            end <= limit,
            end == limit || end == text@.len(),
            forall|after: int| at < after && after + part@.len() <= limit ==> !occurs_at(text@, part@, insensitive, after),
        decreases at,
    {
        if occurs_here(text, part, insensitive, at) {
            return Some(at);
        }
        if at == 0 {
            return None;
        }
        at -= 1;
    }
}

}
