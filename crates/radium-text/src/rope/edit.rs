use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;
#[cfg(verus_only)]
use vstd::utf8::{encode_utf8, is_char_boundary};

#[cfg(verus_only)]
use super::joined::{
    chunk_bytes, joined, lemma_boundary_in_chunk, lemma_joined_concat, lemma_prefix_grows,
    lemma_split_inside,
};
#[cfg(verus_only)]
use super::pieces::{chunks_fit, lemma_fit_parts, lemma_fit_skip, lemma_fit_take};
#[cfg(verus_only)]
use super::spliced;

use super::pieces::{byte_length, push_pieces};
use super::{EditError, Rope};
use crate::span::Span;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

spec fn head_part(chunks: Seq<String>, first: int, head: int) -> Seq<u8> {
    if first < chunks.len() {
        chunk_bytes(chunks[first]).take(head)
    } else {
        Seq::empty()
    }
}

spec fn tail_part(chunks: Seq<String>, last: int, tail: int) -> Seq<u8> {
    if last < chunks.len() {
        chunk_bytes(chunks[last]).skip(tail)
    } else {
        Seq::empty()
    }
}

proof fn lemma_cut_parts(chunks: Seq<String>, index: int, inner: int)
    requires
        0 <= index <= chunks.len(),
        joined(chunks.take(index)).len() + inner <= joined(chunks).len(),
        index < chunks.len() ==> 0 <= inner <= chunk_bytes(chunks[index]).len(),
        index == chunks.len() ==> inner == 0,
    ensures
        joined(chunks).take(joined(chunks.take(index)).len() + inner) == joined(chunks.take(index))
            + head_part(chunks, index, inner),
        joined(chunks).skip(joined(chunks.take(index)).len() + inner) == tail_part(
            chunks,
            index,
            inner,
        ) + joined(chunks.skip(if index < chunks.len() { index + 1 } else { index })),
{
    if index < chunks.len() {
        lemma_split_inside(chunks, index, inner);
    } else {
        assert(chunks.take(index) =~= chunks);
        assert(chunks.skip(index) =~= Seq::<String>::empty());
        assert(joined(chunks).take(joined(chunks).len() as int) =~= joined(chunks) + Seq::<
            u8,
        >::empty());
        assert(joined(chunks).skip(joined(chunks).len() as int) =~= Seq::<u8>::empty() + joined(
            Seq::<String>::empty(),
        ));
    }
}

proof fn lemma_edit_result(
    chunks: Seq<String>,
    first: int,
    head: int,
    last: int,
    tail: int,
    after: int,
    text: Seq<u8>,
)
    requires
        0 <= first <= chunks.len(),
        0 <= last <= chunks.len(),
        after == if last < chunks.len() { last + 1 } else { last },
        joined(chunks.take(first)).len() + head <= joined(chunks.take(last)).len() + tail,
        joined(chunks.take(last)).len() + tail <= joined(chunks).len(),
        first < chunks.len() ==> 0 <= head <= chunk_bytes(chunks[first]).len(),
        first == chunks.len() ==> head == 0,
        last < chunks.len() ==> 0 <= tail <= chunk_bytes(chunks[last]).len(),
        last == chunks.len() ==> tail == 0,
    ensures
        joined(chunks.take(first)) + (head_part(chunks, first, head) + text + tail_part(
            chunks,
            last,
            tail,
        )) + joined(chunks.skip(after)) == spliced(
            joined(chunks),
            joined(chunks.take(first)).len() + head,
            joined(chunks.take(last)).len() + tail,
            text,
        ),
{
    lemma_cut_parts(chunks, first, head);
    lemma_cut_parts(chunks, last, tail);
    assert(joined(chunks.take(first)) + (head_part(chunks, first, head) + text + tail_part(
        chunks,
        last,
        tail,
    )) + joined(chunks.skip(after)) =~= spliced(
        joined(chunks),
        joined(chunks.take(first)).len() + head,
        joined(chunks.take(last)).len() + tail,
        text,
    ));
}

fn splice_chunks(mut chunks: Vec<String>, first: usize, after: usize, middle: &str) -> (result:
    Vec<String>)
    requires
        first <= after <= chunks@.len(),
        chunks_fit(chunks@),
    ensures
        joined(result@) == joined(chunks@.take(first as int)) + middle.spec_bytes() + joined(
            chunks@.skip(after as int),
        ),
        chunks_fit(result@),
{
    let ghost original = chunks@;
    let mut after_part = chunks.split_off(after);
    chunks.truncate(first);
    proof {
        assert(chunks@ =~= original.take(first as int));
        lemma_fit_take(original, first as int);
        lemma_fit_skip(original, after as int);
    }
    push_pieces(&mut chunks, middle);
    let ghost built = chunks@;
    chunks.append(&mut after_part);
    proof {
        lemma_joined_concat(built, original.skip(after as int));
        lemma_fit_parts(chunks@, built, original.skip(after as int));
    }
    chunks
}

impl Rope {
    fn middle(&self, first: usize, head: usize, last: usize, tail: usize, text: &str) -> (result:
        String)
        requires
            first <= self.chunks@.len(),
            last <= self.chunks@.len(),
            first < self.chunks@.len() ==> head <= chunk_bytes(self.chunks@[first as int]).len()
                && is_char_boundary(chunk_bytes(self.chunks@[first as int]), head as int),
            last < self.chunks@.len() ==> tail <= chunk_bytes(self.chunks@[last as int]).len()
                && is_char_boundary(chunk_bytes(self.chunks@[last as int]), tail as int),
        ensures
            encode_utf8(result@) == head_part(self.chunks@, first as int, head as int)
                + text.spec_bytes() + tail_part(self.chunks@, last as int, tail as int),
    {
        let mut result = String::new();
        if first < self.chunks.len() {
            let (kept, _) = self.chunks[first].as_str().split_at(head);
            result.push_str(kept);
        }
        assert(encode_utf8(result@) =~= head_part(self.chunks@, first as int, head as int));
        result.push_str(text);
        if last < self.chunks.len() {
            let (_, kept) = self.chunks[last].as_str().split_at(tail);
            result.push_str(kept);
        }
        assert(encode_utf8(result@) =~= head_part(self.chunks@, first as int, head as int)
            + text.spec_bytes() + tail_part(self.chunks@, last as int, tail as int));
        result
    }

    pub fn replace(&mut self, span: Span, text: &str) -> (result: Result<(), EditError>)
        ensures
            match result {
                Ok(()) => final(self).spec_bytes() == spliced(
                    old(self).spec_bytes(),
                    span.spec_start(),
                    span.spec_end(),
                    text.spec_bytes(),
                ),
                Err(EditError::OutOfRange) => span.spec_end() > old(self).spec_bytes().len()
                    && final(self).spec_bytes() == old(self).spec_bytes(),
                Err(EditError::NotCharBoundary) => (!is_char_boundary(
                    old(self).spec_bytes(),
                    span.spec_start(),
                ) || !is_char_boundary(old(self).spec_bytes(), span.spec_end()))
                    && final(self).spec_bytes() == old(self).spec_bytes(),
                Err(EditError::TooLong) => old(self).spec_bytes().len() - span.spec_len()
                    + text.spec_bytes().len() > usize::MAX && final(self).spec_bytes() == old(
                    self,
                ).spec_bytes(),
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
        if self.len() - (end - start) > usize::MAX - byte_length(text) {
            return Err(EditError::TooLong);
        }
        self.splice(start, end, text);
        Ok(())
    }

    pub(crate) fn splice(&mut self, start: usize, end: usize, text: &str)
        requires
            start <= end <= old(self).spec_bytes().len(),
            is_char_boundary(old(self).spec_bytes(), start as int),
            is_char_boundary(old(self).spec_bytes(), end as int),
            old(self).spec_bytes().len() - (end - start) + text.spec_bytes().len() <= usize::MAX,
        ensures
            final(self).spec_bytes() == spliced(
                old(self).spec_bytes(),
                start as int,
                end as int,
                text.spec_bytes(),
            ),
    {
        proof {
            use_type_invariant(&*self);
        }
        let length = self.len() - (end - start) + byte_length(text);
        let (first, head) = self.locate(start);
        let (last, tail) = self.locate(end);
        let ghost chunks = self.chunks@;
        proof {
            if last < first {
                lemma_prefix_grows(chunks, last as int, first as int);
            }
            if first < chunks.len() {
                lemma_boundary_in_chunk(chunks, first as int, head as int);
            }
            if last < chunks.len() {
                lemma_boundary_in_chunk(chunks, last as int, tail as int);
            }
        }
        let middle = self.middle(first, head, last, tail, text);
        let mut previous = Rope::new();
        core::mem::swap(self, &mut previous);
        proof {
            use_type_invariant(&previous);
        }
        let Rope { chunks: pieces, length: _ } = previous;
        let after_index = if last < pieces.len() {
            last + 1
        } else {
            pieces.len()
        };
        let pieces = splice_chunks(pieces, first, after_index, middle.as_str());
        proof {
            lemma_edit_result(
                chunks,
                first as int,
                head as int,
                last as int,
                tail as int,
                after_index as int,
                text.spec_bytes(),
            );
        }
        *self = Rope { chunks: pieces, length };
    }
}

}
