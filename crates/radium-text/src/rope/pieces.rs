use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;
#[cfg(verus_only)]
use vstd::utf8::is_char_boundary;

#[cfg(verus_only)]
use super::joined::{chunk_bytes, joined, lemma_boundary_near, lemma_joined_push};

use super::MAX_CHUNK;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

pub open spec fn chunks_fit(chunks: Seq<String>) -> bool {
    forall|index: int|
        0 <= index < chunks.len() ==> 0 < #[trigger] chunk_bytes(chunks[index]).len() <= MAX_CHUNK
}

pub proof fn lemma_fit_parts(chunks: Seq<String>, left: Seq<String>, right: Seq<String>)
    requires
        chunks_fit(left),
        chunks_fit(right),
        chunks == left + right,
    ensures
        chunks_fit(chunks),
{
    assert forall|index: int| 0 <= index < chunks.len() implies 0 < #[trigger] chunk_bytes(
        chunks[index],
    ).len() <= MAX_CHUNK by {
        if index < left.len() {
            assert(chunks[index] == left[index]);
        } else {
            assert(chunks[index] == right[index - left.len()]);
        }
    }
}

pub proof fn lemma_fit_skip(chunks: Seq<String>, count: int)
    requires
        chunks_fit(chunks),
        0 <= count <= chunks.len(),
    ensures
        chunks_fit(chunks.skip(count)),
{
    assert forall|index: int| 0 <= index < chunks.skip(count).len() implies 0
        < #[trigger] chunk_bytes(chunks.skip(count)[index]).len() <= MAX_CHUNK by {
        assert(chunks.skip(count)[index] == chunks[index + count]);
    }
}

pub proof fn lemma_fit_take(chunks: Seq<String>, count: int)
    requires
        chunks_fit(chunks),
        0 <= count <= chunks.len(),
    ensures
        chunks_fit(chunks.take(count)),
{
    assert forall|index: int| 0 <= index < chunks.take(count).len() implies 0
        < #[trigger] chunk_bytes(chunks.take(count)[index]).len() <= MAX_CHUNK by {
        assert(chunks.take(count)[index] == chunks[index]);
    }
}

#[allow(clippy::needless_as_bytes, reason = "Verus knows the bound of a slice length, not of str::len")]
#[must_use]
pub fn byte_length(text: &str) -> (result: usize)
    ensures
        result == text.spec_bytes().len(),
{
    text.as_bytes().len()
}

fn cut_point(rest: &str) -> (cut: usize)
    requires
        rest.spec_bytes().len() > 0,
    ensures
        0 < cut <= rest.spec_bytes().len(),
        cut <= MAX_CHUNK,
        is_char_boundary(rest.spec_bytes(), cut as int),
{
    let length = byte_length(rest);
    if length <= MAX_CHUNK {
        return length;
    }
    proof {
        lemma_boundary_near(rest.spec_bytes(), MAX_CHUNK as int);
    }
    let ghost witness = choose|boundary: int|
        MAX_CHUNK - 3 <= boundary <= MAX_CHUNK && 0 <= boundary && is_char_boundary(
            rest.spec_bytes(),
            boundary,
        );
    let mut at = MAX_CHUNK;
    while !rest.is_char_boundary(at)
        invariant
            witness <= at <= MAX_CHUNK,
            MAX_CHUNK - 3 <= witness,
            MAX_CHUNK < rest.spec_bytes().len(),
            is_char_boundary(rest.spec_bytes(), witness),
        decreases at,
    {
        at -= 1;
    }
    at
}

pub fn push_pieces(chunks: &mut Vec<String>, text: &str)
    requires
        chunks_fit(old(chunks)@),
    ensures
        joined(final(chunks)@) == joined(old(chunks)@) + text.spec_bytes(),
        old(chunks)@.len() <= final(chunks)@.len(),
        final(chunks)@.take(old(chunks)@.len() as int) == old(chunks)@,
        chunks_fit(final(chunks)@),
{
    let ghost start = chunks@;
    let mut rest = text;
    while byte_length(rest) > 0
        invariant
            joined(chunks@) + rest.spec_bytes() == joined(start) + text.spec_bytes(),
            start.len() <= chunks@.len(),
            chunks@.take(start.len() as int) == start,
            chunks_fit(chunks@),
        decreases rest.spec_bytes().len(),
    {
        let cut = cut_point(rest);
        let (head, tail) = rest.split_at(cut);
        let chunk = head.to_owned();
        proof {
            lemma_joined_push(chunks@, chunk);
            assert(chunk_bytes(chunk) == head.spec_bytes());
            assert(rest.spec_bytes() =~= head.spec_bytes() + tail.spec_bytes());
            assert(joined(chunks@) + head.spec_bytes() + tail.spec_bytes() =~= joined(chunks@)
                + rest.spec_bytes());
            assert(chunks@.push(chunk).take(start.len() as int) =~= chunks@.take(
                start.len() as int,
            ));
        }
        chunks.push(chunk);
        rest = tail;
    }
    proof {
        assert(joined(chunks@) =~= joined(start) + text.spec_bytes());
    };
}

}
