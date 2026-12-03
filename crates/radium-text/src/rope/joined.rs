use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::utf8::{
    encode_utf8, is_char_boundary, length_of_first_scalar, pop_first_scalar, valid_utf8,
};

verus! {

broadcast use vstd::utf8::group_utf8_lib;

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

pub proof fn lemma_joined_concat(left: Seq<String>, right: Seq<String>)
    ensures
        joined(left + right) == joined(left) + joined(right),
    decreases right.len(),
{
    if right.len() == 0 {
        assert(left + right =~= left);
        assert(joined(left) + joined(right) =~= joined(left));
    } else {
        assert((left + right).drop_last() =~= left + right.drop_last());
        lemma_joined_concat(left, right.drop_last());
        assert(joined(left) + joined(right.drop_last()) + chunk_bytes(right.last()) =~= joined(left)
            + (joined(right.drop_last()) + chunk_bytes(right.last())));
    }
}

pub proof fn lemma_joined_around(chunks: Seq<String>, index: int)
    requires
        0 <= index < chunks.len(),
    ensures
        joined(chunks) == joined(chunks.take(index)) + chunk_bytes(chunks[index]) + joined(
            chunks.skip(index + 1),
        ),
{
    assert(chunks =~= chunks.take(index + 1) + chunks.skip(index + 1));
    lemma_joined_concat(chunks.take(index + 1), chunks.skip(index + 1));
    lemma_joined_take(chunks, index);
}

pub proof fn lemma_joined_valid(chunks: Seq<String>)
    ensures
        valid_utf8(joined(chunks)),
    decreases chunks.len(),
{
    if chunks.len() > 0 {
        lemma_joined_valid(chunks.drop_last());
        assert(valid_utf8(chunk_bytes(chunks.last())));
    }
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

}
