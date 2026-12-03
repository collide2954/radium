use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;
#[cfg(verus_only)]
use vstd::utf8::{encode_utf8, is_char_boundary, is_continuation_byte, valid_utf8};

#[cfg(verus_only)]
use super::joined::{
    chunk_bytes, joined, lemma_boundary_in_chunk, lemma_joined_around, lemma_joined_take,
    lemma_joined_valid, lemma_prefix_within,
};

use super::{EditError, Rope};
use crate::span::Span;

#[cfg(test)]
mod tests;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

spec fn clamp(value: int, low: int, high: int) -> int {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

proof fn lemma_boundary_in_prefix(bytes: Seq<u8>, low: int, high: int)
    requires
        valid_utf8(bytes),
        0 <= low <= high <= bytes.len(),
        is_char_boundary(bytes, low),
        is_char_boundary(bytes, high),
    ensures
        is_char_boundary(bytes.subrange(0, high), low),
{
    let prefix = bytes.subrange(0, high);
    assert(valid_utf8(prefix));
    assert(is_char_boundary(prefix, 0));
    assert(is_char_boundary(prefix, prefix.len() as int));
    if 0 < low < high {
        assert(prefix[low] == bytes[low]);
        assert(is_char_boundary(bytes, low) <==> !is_continuation_byte(bytes[low]));
        assert(is_char_boundary(prefix, low) <==> !is_continuation_byte(prefix[low]));
    }
}

proof fn lemma_slice_step(
    chunks: Seq<String>,
    index: int,
    start: int,
    end: int,
    before: int,
    low: int,
    high: int,
)
    requires
        0 <= index < chunks.len(),
        before == joined(chunks.take(index)).len(),
        0 <= start <= end <= joined(chunks).len(),
        is_char_boundary(joined(chunks), start),
        is_char_boundary(joined(chunks), end),
        before < end,
        before < start ==> start - before < chunk_bytes(chunks[index]).len(),
        low == if before < start { start - before } else { 0 },
        high == if end - before < chunk_bytes(chunks[index]).len() { end - before } else {
            chunk_bytes(chunks[index]).len() as int
        },
    ensures
        joined(chunks.take(index + 1)).len() == before + chunk_bytes(chunks[index]).len(),
        before + chunk_bytes(chunks[index]).len() <= joined(chunks).len(),
        low <= high <= chunk_bytes(chunks[index]).len(),
        is_char_boundary(chunk_bytes(chunks[index]), low),
        is_char_boundary(chunk_bytes(chunks[index]), high),
        joined(chunks).subrange(start, clamp(before, start, end)) + chunk_bytes(
            chunks[index],
        ).subrange(low, high) == joined(chunks).subrange(
            start,
            clamp(before + chunk_bytes(chunks[index]).len(), start, end),
        ),
{
    let piece = chunk_bytes(chunks[index]);
    lemma_joined_valid(chunks);
    lemma_joined_around(chunks, index);
    lemma_joined_take(chunks, index);
    lemma_prefix_within(chunks, index + 1);
    assert(is_char_boundary(piece, 0));
    assert(is_char_boundary(piece, piece.len() as int));
    if 0 < low {
        lemma_boundary_in_chunk(chunks, index, low);
    }
    if high < piece.len() {
        lemma_boundary_in_chunk(chunks, index, high);
    }
    assert(joined(chunks).subrange(start, clamp(before, start, end)) + piece.subrange(low, high)
        =~= joined(chunks).subrange(start, clamp(before + piece.len(), start, end)));
}

impl Rope {
    fn chunk_part(&self, index: usize, low: usize, high: usize) -> (result: &str)
        requires
            index < self.chunks@.len(),
            low <= high <= chunk_bytes(self.chunks@[index as int]).len(),
            is_char_boundary(chunk_bytes(self.chunks@[index as int]), low as int),
            is_char_boundary(chunk_bytes(self.chunks@[index as int]), high as int),
        ensures
            encode_utf8(result@) == chunk_bytes(self.chunks@[index as int]).subrange(
                low as int,
                high as int,
            ),
    {
        let chunk_text = self.chunks[index].as_str();
        proof {
            lemma_boundary_in_prefix(chunk_text.spec_bytes(), low as int, high as int);
        }
        let (left, _) = chunk_text.split_at(high);
        let (_, part) = left.split_at(low);
        proof {
            assert(part.spec_bytes() =~= chunk_text.spec_bytes().subrange(low as int, high as int));
        }
        part
    }

    fn collect(&self, first: usize, head: usize, start: usize, end: usize) -> (result: String)
        requires
            first <= self.chunks@.len(),
            joined(self.chunks@.take(first as int)).len() + head == start,
            first < self.chunks@.len() ==> head < chunk_bytes(self.chunks@[first as int]).len(),
            start <= end <= self.spec_bytes().len(),
            is_char_boundary(self.spec_bytes(), start as int),
            is_char_boundary(self.spec_bytes(), end as int),
        ensures
            encode_utf8(result@) == self.spec_bytes().subrange(start as int, end as int),
    {
        proof {
            use_type_invariant(self);
        }
        let ghost chunks = self.chunks@;
        let mut text = String::new();
        let mut index = first;
        let mut before = start - head;
        while index < self.chunks.len() && before < end
            invariant
                chunks == self.chunks@,
                first <= index <= chunks.len(),
                before == joined(chunks.take(index as int)).len(),
                start <= end <= joined(chunks).len(),
                joined(chunks).len() <= usize::MAX,
                is_char_boundary(joined(chunks), start as int),
                is_char_boundary(joined(chunks), end as int),
                index == first ==> before + head == start,
                index == first && first < chunks.len() ==> head < chunk_bytes(
                    chunks[first as int],
                ).len(),
                index > first ==> start <= before,
                encode_utf8(text@) == joined(chunks).subrange(
                    start as int,
                    clamp(before as int, start as int, end as int),
                ),
            decreases chunks.len() - index,
        {
            let length = self.chunk_length(index);
            let low = start.saturating_sub(before);
            let high = if end - before < length {
                end - before
            } else {
                length
            };
            proof {
                lemma_slice_step(
                    chunks,
                    index as int,
                    start as int,
                    end as int,
                    before as int,
                    low as int,
                    high as int,
                );
            }
            let ghost previous = text@;
            let part = self.chunk_part(index, low, high);
            text.push_str(part);
            proof {
                assert(encode_utf8(text@) == encode_utf8(previous) + encode_utf8(part@));
            }
            before += length;
            index += 1;
        }
        proof {
            if index == chunks.len() {
                assert(chunks.take(index as int) =~= chunks);
            }
        }
        text
    }

    pub fn slice(&self, span: Span) -> (result: Result<String, EditError>)
        ensures
            match result {
                Ok(text) => span.spec_end() <= self.spec_bytes().len() && is_char_boundary(
                    self.spec_bytes(),
                    span.spec_start(),
                ) && is_char_boundary(self.spec_bytes(), span.spec_end()) && encode_utf8(text@)
                    == self.spec_bytes().subrange(span.spec_start(), span.spec_end()),
                Err(EditError::OutOfRange) => span.spec_end() > self.spec_bytes().len(),
                Err(EditError::NotCharBoundary) => !is_char_boundary(
                    self.spec_bytes(),
                    span.spec_start(),
                ) || !is_char_boundary(self.spec_bytes(), span.spec_end()),
                Err(EditError::TooLong) => false,
            },
    {
        let start = span.start();
        let end = span.end();
        if end > self.len() {
            return Err(EditError::OutOfRange);
        }
        if !self.is_char_boundary(start) || !self.is_char_boundary(end) {
            return Err(EditError::NotCharBoundary);
        }
        let (first, head) = self.locate(start);
        Ok(self.collect(first, head, start, end))
    }
}

}
