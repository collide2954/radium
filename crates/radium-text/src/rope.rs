use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;
#[cfg(verus_only)]
use vstd::utf8::{encode_utf8, is_char_boundary, is_continuation_byte};

#[cfg(verus_only)]
use self::joined::{
    chunk_bytes, joined, lemma_boundary_near, lemma_joined_around, lemma_joined_push,
    lemma_joined_take, lemma_joined_valid,
};

mod joined;

#[cfg(test)]
mod tests;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

pub const MAX_CHUNK: usize = 1024;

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

    fn chunk_length(&self, index: usize) -> (result: usize)
        requires
            index < self.chunks@.len(),
        ensures
            result == chunk_bytes(self.chunks@[index as int]).len(),
    {
        byte_length(self.chunks[index].as_str())
    }

    fn locate(&self, offset: usize) -> (result: (usize, usize))
        requires
            offset <= self.spec_bytes().len(),
        ensures
            result.0 <= self.chunks@.len(),
            joined(self.chunks@.take(result.0 as int)).len() + result.1 == offset,
            result.0 < self.chunks@.len() ==> result.1 < chunk_bytes(
                self.chunks@[result.0 as int],
            ).len(),
            result.0 == self.chunks@.len() ==> result.1 == 0,
    {
        let mut index: usize = 0;
        let mut before: usize = 0;
        while index < self.chunks.len() && offset - before >= self.chunk_length(index)
            invariant
                index <= self.chunks@.len(),
                before == joined(self.chunks@.take(index as int)).len(),
                before <= offset,
                offset <= joined(self.chunks@).len(),
            decreases self.chunks@.len() - index,
        {
            proof {
                lemma_joined_take(self.chunks@, index as int);
            }
            before += self.chunk_length(index);
            index += 1;
        }
        proof {
            if index == self.chunks@.len() {
                assert(self.chunks@.take(index as int) =~= self.chunks@);
            }
        }
        (index, offset - before)
    }

    #[must_use]
    pub fn is_char_boundary(&self, offset: usize) -> (result: bool)
        ensures
            result == is_char_boundary(self.spec_bytes(), offset as int),
    {
        proof {
            use_type_invariant(self);
            lemma_joined_valid(self.chunks@);
        }
        if offset > self.length {
            return false;
        }
        let (index, inner) = self.locate(offset);
        if index == self.chunks.len() {
            proof {
                assert(self.chunks@.take(index as int) =~= self.chunks@);
                assert(is_char_boundary(joined(self.chunks@), joined(self.chunks@).len() as int));
            }
            return true;
        }
        let result = self.chunks[index].as_str().is_char_boundary(inner);
        proof {
            let chunks = self.chunks@;
            let piece = chunk_bytes(chunks[index as int]);
            lemma_joined_around(chunks, index as int);
            assert(joined(chunks)[offset as int] == piece[inner as int]);
            assert(is_char_boundary(piece, inner as int) <==> !is_continuation_byte(
                piece[inner as int],
            ));
            if offset > 0 {
                assert(is_char_boundary(joined(chunks), offset as int) <==> !is_continuation_byte(
                    joined(chunks)[offset as int],
                ));
            }
        }
        result
    }
}

}
