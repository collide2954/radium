use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::utf8::{
    encode_utf8, is_char_boundary, is_continuation_byte, length_of_first_scalar, pop_first_scalar,
    valid_utf8,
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

pub proof fn lemma_boundary_in_chunk(chunks: Seq<String>, index: int, inner: int)
    requires
        0 <= index < chunks.len(),
        0 <= inner < chunk_bytes(chunks[index]).len(),
    ensures
        is_char_boundary(joined(chunks), joined(chunks.take(index)).len() + inner)
            == is_char_boundary(chunk_bytes(chunks[index]), inner),
{
    let piece = chunk_bytes(chunks[index]);
    let offset = joined(chunks.take(index)).len() + inner;
    lemma_joined_valid(chunks);
    lemma_joined_around(chunks, index);
    assert(valid_utf8(piece));
    assert(joined(chunks)[offset] == piece[inner]);
    assert(is_char_boundary(piece, inner) <==> !is_continuation_byte(piece[inner]));
    if offset > 0 {
        assert(is_char_boundary(joined(chunks), offset) <==> !is_continuation_byte(
            joined(chunks)[offset],
        ));
    } else {
        assert(is_char_boundary(joined(chunks), 0));
        assert(is_char_boundary(piece, 0));
    }
}

pub proof fn lemma_prefix_grows(chunks: Seq<String>, low: int, high: int)
    requires
        0 <= low < high <= chunks.len(),
    ensures
        joined(chunks.take(low)).len() + chunk_bytes(chunks[low]).len() <= joined(
            chunks.take(high),
        ).len(),
{
    assert(chunks.take(high) =~= chunks.take(low + 1) + chunks.take(high).skip(low + 1));
    lemma_joined_concat(chunks.take(low + 1), chunks.take(high).skip(low + 1));
    lemma_joined_take(chunks, low);
}

pub proof fn lemma_split_inside(chunks: Seq<String>, index: int, inner: int)
    requires
        0 <= index < chunks.len(),
        0 <= inner <= chunk_bytes(chunks[index]).len(),
    ensures
        joined(chunks).take(joined(chunks.take(index)).len() + inner) == joined(chunks.take(index))
            + chunk_bytes(chunks[index]).take(inner),
        joined(chunks).skip(joined(chunks.take(index)).len() + inner) == chunk_bytes(
            chunks[index],
        ).skip(inner) + joined(chunks.skip(index + 1)),
{
    let before = joined(chunks.take(index));
    let piece = chunk_bytes(chunks[index]);
    let after = joined(chunks.skip(index + 1));
    lemma_joined_around(chunks, index);
    assert((before + piece + after).take(before.len() + inner) =~= before + piece.take(inner));
    assert((before + piece + after).skip(before.len() + inner) =~= piece.skip(inner) + after);
}

pub proof fn lemma_prefix_within(chunks: Seq<String>, count: int)
    requires
        0 <= count <= chunks.len(),
    ensures
        joined(chunks.take(count)).len() <= joined(chunks).len(),
{
    assert(chunks =~= chunks.take(count) + chunks.skip(count));
    lemma_joined_concat(chunks.take(count), chunks.skip(count));
}

}
