use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;
#[cfg(verus_only)]
use vstd::utf8::{encode_utf8, is_char_boundary, valid_utf8};

#[cfg(verus_only)]
use self::joined::{
    chunk_bytes, joined, lemma_boundary_in_chunk, lemma_joined_take, lemma_joined_valid,
};
#[cfg(verus_only)]
use self::pieces::chunks_fit;

pub(crate) use self::pieces::byte_length;
use self::pieces::push_pieces;

mod columns;
mod edit;
mod joined;
mod lines;
mod navigate;
mod pieces;
mod slice;
mod units;

#[cfg(test)]
mod tests;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

pub const MAX_CHUNK: usize = 1024;

pub open spec fn spliced(bytes: Seq<u8>, start: int, end: int, text: Seq<u8>) -> Seq<u8> {
    bytes.take(start) + text + bytes.skip(end)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EditError {
    OutOfRange,
    NotCharBoundary,
    TooLong,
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
        &&& chunks_fit(self.chunks@)
    }

    pub closed spec fn spec_bytes(&self) -> Seq<u8> {
        joined(self.chunks@)
    }

    pub proof fn lemma_fits(tracked &self)
        ensures
            self.spec_bytes().len() <= usize::MAX,
    {
        use_type_invariant(self);
    }

    pub proof fn lemma_valid(tracked &self)
        ensures
            valid_utf8(self.spec_bytes()),
    {
        use_type_invariant(self);
        lemma_joined_valid(self.chunks@);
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
        push_pieces(&mut chunks, text);
        proof {
            assert(joined(Seq::<String>::empty()) + text.spec_bytes() =~= text.spec_bytes());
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

    #[allow(clippy::redundant_as_str, reason = "Verus specifies str::as_bytes, not String::as_bytes")]
    fn chunk_slice(&self, index: usize) -> (result: &[u8])
        requires
            index < self.chunks@.len(),
        ensures
            result@ == chunk_bytes(self.chunks@[index as int]),
    {
        self.chunks[index].as_str().as_bytes()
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
            lemma_boundary_in_chunk(self.chunks@, index as int, inner as int);
        }
        result
    }
}

}
