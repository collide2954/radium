use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;
#[cfg(verus_only)]
use vstd::utf8::{
    encode_utf8, is_char_boundary, length_of_first_scalar, pop_first_scalar, valid_utf8,
};

#[cfg(test)]
mod tests;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

pub const MAX_CHUNK: usize = 1024;

pub open spec fn chunk_bytes(chunk: String) -> Seq<u8> {
    encode_utf8(chunk@)
}

pub open spec fn joined(chunks: Seq<String>) -> Seq<u8>
    decreases chunks.len(),
{
    if chunks.len() == 0 {
        Seq::empty()
    } else {
        joined(chunks.drop_last()) + chunk_bytes(chunks.last())
    }
}

pub proof fn lemma_joined_push(chunks: Seq<String>, chunk: String)
    ensures
        joined(chunks.push(chunk)) == joined(chunks) + chunk_bytes(chunk),
{
    assert(chunks.push(chunk).drop_last() =~= chunks);
}

pub proof fn lemma_joined_take(chunks: Seq<String>, count: int)
    requires
        0 <= count < chunks.len(),
    ensures
        joined(chunks.take(count + 1)) == joined(chunks.take(count)) + chunk_bytes(chunks[count]),
{
    assert(chunks.take(count + 1) =~= chunks.take(count).push(chunks[count]));
    lemma_joined_push(chunks.take(count), chunks[count]);
}

pub proof fn lemma_boundary_near(bytes: Seq<u8>, index: int)
    requires
        valid_utf8(bytes),
        0 <= index <= bytes.len(),
    ensures
        exists|boundary: int|
            index - 3 <= boundary <= index && 0 <= boundary && is_char_boundary(
                bytes,
                boundary,
            ),
    decreases bytes.len(),
{
    if index <= 3 {
        assert(is_char_boundary(bytes, 0));
    } else {
        let width = length_of_first_scalar(bytes);
        let tail = pop_first_scalar(bytes);
        assert(tail.len() == bytes.len() - width);
        lemma_boundary_near(tail, index - width);
        let found = choose|found: int|
            index - width - 3 <= found <= index - width && 0 <= found && is_char_boundary(
                tail,
                found,
            );
        assert(is_char_boundary(bytes, found + width));
    }
}

#[allow(clippy::needless_as_bytes, reason = "Verus knows the bound of a slice length, not of str::len")]
fn byte_length(text: &str) -> (result: usize)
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

pub struct Rope {
    chunks: Vec<String>,
    length: usize,
}

impl Default for Rope {
    fn default() -> Rope {
        Rope::new()
    }
}

impl Rope {
    #[verifier::type_invariant]
    spec fn well_formed(self) -> bool {
        &&& self.length == joined(self.chunks@).len()
        &&& forall|index: int|
            0 <= index < self.chunks@.len() ==> 0 < #[trigger] chunk_bytes(self.chunks@[index]).len()
                <= MAX_CHUNK
    }

    pub closed spec fn spec_bytes(&self) -> Seq<u8> {
        joined(self.chunks@)
    }

    #[must_use]
    pub fn new() -> (result: Rope)
        ensures
            result.spec_bytes() == Seq::<u8>::empty(),
    {
        Rope { chunks: Vec::new(), length: 0 }
    }

    #[must_use]
    pub fn from_text(text: &str) -> (result: Rope)
        ensures
            result.spec_bytes() == text.spec_bytes(),
    {
        let mut chunks: Vec<String> = Vec::new();
        let mut rest = text;
        while byte_length(rest) > 0
            invariant
                joined(chunks@) + rest.spec_bytes() == text.spec_bytes(),
                forall|index: int|
                    0 <= index < chunks@.len() ==> 0 < #[trigger] chunk_bytes(chunks@[index]).len()
                        <= MAX_CHUNK,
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
            }
            chunks.push(chunk);
            rest = tail;
        }
        proof {
            assert(joined(chunks@) =~= text.spec_bytes());
        }
        Rope { chunks, length: byte_length(text) }
    }

    #[must_use]
    pub fn len(&self) -> (result: usize)
        ensures
            result == self.spec_bytes().len(),
    {
        proof {
            use_type_invariant(self);
        }
        self.length
    }

    #[must_use]
    pub fn is_empty(&self) -> (result: bool)
        ensures
            result == (self.spec_bytes().len() == 0),
    {
        proof {
            use_type_invariant(self);
        }
        self.length == 0
    }

    #[must_use]
    pub fn to_text(&self) -> (result: String)
        ensures
            encode_utf8(result@) == self.spec_bytes(),
    {
        let mut text = String::new();
        let mut index = 0;
        while index < self.chunks.len()
            invariant
                index <= self.chunks@.len(),
                encode_utf8(text@) == joined(self.chunks@.take(index as int)),
            decreases self.chunks@.len() - index,
        {
            proof {
                lemma_joined_take(self.chunks@, index as int);
            }
            text.push_str(self.chunks[index].as_str());
            index += 1;
        }
        proof {
            assert(self.chunks@.take(index as int) =~= self.chunks@);
        }
        text
    }
}

}
