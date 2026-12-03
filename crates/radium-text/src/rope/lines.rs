use vstd::prelude::*;

#[cfg(verus_only)]
use super::joined::{
    chunk_bytes, joined, lemma_joined_around, lemma_joined_take, lemma_prefix_within,
    lemma_split_inside,
};
#[cfg(verus_only)]
use crate::lines::{
    lemma_line_feeds_bound, lemma_line_feeds_concat, lemma_line_feeds_take, line_feeds,
};

use super::Rope;
use crate::lines::{count_line_feeds, find_line_feed};

#[cfg(test)]
mod tests;

verus! {

proof fn lemma_line_found(chunks: Seq<String>, index: int, at: int, number: nat)
    requires
        0 <= index < chunks.len(),
        0 <= at < chunk_bytes(chunks[index]).len(),
        chunk_bytes(chunks[index])[at] == 10u8,
        line_feeds(chunk_bytes(chunks[index]).take(at)) == number,
    ensures
        joined(chunks.take(index)).len() + at + 1 <= joined(chunks).len(),
        line_feeds(joined(chunks).take(joined(chunks.take(index)).len() + at + 1)) == line_feeds(
            joined(chunks.take(index)),
        ) + number + 1,
        joined(chunks)[joined(chunks.take(index)).len() + at] == 10u8,
{
    let piece = chunk_bytes(chunks[index]);
    let prefix = joined(chunks.take(index));
    let start = prefix.len() + at + 1;
    lemma_split_inside(chunks, index, at + 1);
    lemma_joined_around(chunks, index);
    lemma_line_feeds_take(piece, at);
    lemma_line_feeds_concat(prefix, piece.take(at + 1));
    assert(joined(chunks).take(start)[start - 1] == joined(chunks)[start - 1]);
    assert((prefix + piece.take(at + 1))[start - 1] == piece.take(at + 1)[at]);
}

impl Rope {
    fn chunk_line_feeds(&self, index: usize) -> (result: usize)
        requires
            index < self.chunks@.len(),
        ensures
            result == line_feeds(chunk_bytes(self.chunks@[index as int])),
    {
        let bytes = self.chunk_slice(index);
        let result = count_line_feeds(bytes, bytes.len());
        proof {
            assert(bytes@.take(bytes@.len() as int) =~= bytes@);
        }
        result
    }

    fn line_feeds_before(&self, count: usize) -> (result: usize)
        requires
            count <= self.chunks@.len(),
        ensures
            result == line_feeds(joined(self.chunks@.take(count as int))),
    {
        proof {
            use_type_invariant(self);
        }
        let ghost chunks = self.chunks@;
        let mut total: usize = 0;
        let mut index: usize = 0;
        while index < count
            invariant
                count <= chunks.len(),
                chunks == self.chunks@,
                index <= count,
                total == line_feeds(joined(chunks.take(index as int))),
                joined(chunks).len() <= usize::MAX,
            decreases count - index,
        {
            proof {
                lemma_joined_take(chunks, index as int);
                lemma_line_feeds_concat(
                    joined(chunks.take(index as int)),
                    chunk_bytes(chunks[index as int]),
                );
                lemma_line_feeds_bound(joined(chunks.take(index + 1)));
                lemma_prefix_within(chunks, index + 1);
            }
            total += self.chunk_line_feeds(index);
            index += 1;
        }
        total
    }

    #[must_use]
    pub fn last_line(&self) -> (result: usize)
        ensures
            result == line_feeds(self.spec_bytes()),
    {
        let result = self.line_feeds_before(self.chunks.len());
        proof {
            assert(self.chunks@.take(self.chunks@.len() as int) =~= self.chunks@);
        }
        result
    }

    #[must_use]
    pub fn line_of(&self, offset: usize) -> (result: Option<usize>)
        ensures
            match result {
                Some(line) => offset <= self.spec_bytes().len() && line == line_feeds(
                    self.spec_bytes().take(offset as int),
                ),
                None => offset > self.spec_bytes().len(),
            },
    {
        if offset > self.len() {
            return None;
        }
        let (index, inner) = self.locate(offset);
        let before = self.line_feeds_before(index);
        let ghost chunks = self.chunks@;
        if index == self.chunks.len() {
            proof {
                assert(chunks.take(index as int) =~= chunks);
                assert(joined(chunks).take(offset as int) =~= joined(chunks));
            }
            return Some(before);
        }
        let bytes = self.chunk_slice(index);
        let inside = count_line_feeds(bytes, inner);
        proof {
            lemma_split_inside(chunks, index as int, inner as int);
            lemma_line_feeds_concat(
                joined(chunks.take(index as int)),
                chunk_bytes(chunks[index as int]).take(inner as int),
            );
            lemma_line_feeds_bound(joined(chunks).take(offset as int));
        }
        Some(before + inside)
    }

    #[must_use]
    pub fn line_start(&self, line: usize) -> (result: Option<usize>)
        ensures
            match result {
                Some(start) => start <= self.spec_bytes().len() && line_feeds(
                    self.spec_bytes().take(start as int),
                ) == line && (start == 0 || self.spec_bytes()[start - 1] == 10u8),
                None => line > line_feeds(self.spec_bytes()),
            },
    {
        proof {
            use_type_invariant(self);
        }
        if line == 0 {
            return Some(0);
        }
        let ghost chunks = self.chunks@;
        let target = line - 1;
        let mut seen: usize = 0;
        let mut before: usize = 0;
        let mut index: usize = 0;
        while index < self.chunks.len()
            invariant
                chunks == self.chunks@,
                index <= chunks.len(),
                seen == line_feeds(joined(chunks.take(index as int))),
                before == joined(chunks.take(index as int)).len(),
                seen <= target,
                target + 1 == line,
                joined(chunks).len() <= usize::MAX,
            decreases chunks.len() - index,
        {
            let bytes = self.chunk_slice(index);
            proof {
                lemma_joined_take(chunks, index as int);
                lemma_prefix_within(chunks, index + 1);
            }
            match find_line_feed(bytes, target - seen) {
                Ok(at) => {
                    proof {
                        lemma_line_found(chunks, index as int, at as int, (target - seen) as nat);
                    }
                    return Some(before + at + 1);
                },
                Err(count) => {
                    proof {
                        assert(bytes@.take(bytes@.len() as int) =~= bytes@);
                        lemma_line_feeds_concat(joined(chunks.take(index as int)), bytes@);
                    }
                    seen += count;
                    before += bytes.len();
                    index += 1;
                },
            }
        }
        proof {
            assert(chunks.take(index as int) =~= chunks);
        }
        None
    }
}

}
