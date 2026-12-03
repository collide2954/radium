use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::utf8::is_char_boundary;

#[cfg(verus_only)]
use super::joined::{chunk_bytes, joined, lemma_joined_around};
#[cfg(verus_only)]
use crate::units::units;

use super::Rope;
use crate::units::Unit;

#[cfg(test)]
mod tests;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

impl Rope {
    #[must_use]
    pub fn byte_at(&self, offset: usize) -> (result: Option<u8>)
        ensures
            match result {
                Some(byte) => offset < self.spec_bytes().len() && byte
                    == self.spec_bytes()[offset as int],
                None => offset >= self.spec_bytes().len(),
            },
    {
        if offset >= self.len() {
            return None;
        }
        let (index, inner) = self.locate(offset);
        proof {
            assert(self.chunks@.take(self.chunks@.len() as int) =~= self.chunks@);
            lemma_joined_around(self.chunks@, index as int);
            let prefix = joined(self.chunks@.take(index as int));
            let piece = chunk_bytes(self.chunks@[index as int]);
            assert(self.spec_bytes()[offset as int] == piece[inner as int]);
        }
        Some(self.chunk_slice(index)[inner])
    }

    #[must_use]
    pub fn next_boundary(&self, offset: usize) -> (result: Option<usize>)
        ensures
            match result {
                Some(next) => offset < next <= self.spec_bytes().len() && is_char_boundary(
                    self.spec_bytes(),
                    next as int,
                ) && forall|between: int|
                    offset < between < next ==> !is_char_boundary(self.spec_bytes(), between),
                None => offset >= self.spec_bytes().len(),
            },
    {
        proof {
            self.lemma_valid();
            self.lemma_fits();
            assert(is_char_boundary(self.spec_bytes(), self.spec_bytes().len() as int));
        }
        if offset >= self.len() {
            return None;
        }
        let mut at = offset + 1;
        while !self.is_char_boundary(at)
            invariant
                offset < at <= self.spec_bytes().len(),
                self.spec_bytes().len() <= usize::MAX,
                is_char_boundary(self.spec_bytes(), self.spec_bytes().len() as int),
                forall|between: int|
                    offset < between < at ==> !is_char_boundary(self.spec_bytes(), between),
            decreases self.spec_bytes().len() - at,
        {
            at += 1;
        }
        Some(at)
    }

    #[must_use]
    pub fn floor_boundary(&self, offset: usize) -> (result: usize)
        ensures
            result <= offset,
            result <= self.spec_bytes().len(),
            is_char_boundary(self.spec_bytes(), result as int),
            forall|between: int|
                result < between <= offset && between <= self.spec_bytes().len()
                    ==> !is_char_boundary(self.spec_bytes(), between),
    {
        proof {
            self.lemma_valid();
            assert(is_char_boundary(self.spec_bytes(), 0));
        }
        let length = self.len();
        let mut at = if offset < length {
            offset
        } else {
            length
        };
        while !self.is_char_boundary(at)
            invariant
                at <= offset,
                at <= self.spec_bytes().len(),
                is_char_boundary(self.spec_bytes(), 0),
                forall|between: int|
                    at < between <= offset && between <= self.spec_bytes().len()
                        ==> !is_char_boundary(self.spec_bytes(), between),
            decreases at,
        {
            at -= 1;
        }
        at
    }

    #[must_use]
    pub fn line_end(&self, line: usize) -> (result: Option<usize>)
        ensures
            match result {
                Some(end) => end <= self.spec_bytes().len() && units(
                    Unit::LineFeed,
                    self.spec_bytes().take(end as int),
                ) == line && (end == self.spec_bytes().len() || self.spec_bytes()[end as int]
                    == 10u8),
                None => line > units(Unit::LineFeed, self.spec_bytes()),
            },
    {
        if let Some(at) = self.find_start(line, Unit::LineFeed) {
            return Some(at);
        }
        if self.last_line() == line {
            proof {
                assert(self.spec_bytes().take(self.spec_bytes().len() as int)
                    =~= self.spec_bytes());
            }
            return Some(self.len());
        }
        None
    }
}

}
