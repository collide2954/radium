use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::utf8::{is_char_boundary, is_continuation_byte, pop_first_scalar, valid_utf8};

#[cfg(verus_only)]
use super::{Block, covered, well_cut};

verus! {

broadcast use vstd::utf8::group_utf8_lib;

pub open spec fn cut(bytes: Seq<u8>, at: int) -> bool {
    ||| at == 0
    ||| at == bytes.len()
    ||| 0 < at < bytes.len() && bytes[at - 1] == 10
}

proof fn lemma_after_ascii(bytes: Seq<u8>, index: int)
    requires
        valid_utf8(bytes),
        0 <= index < bytes.len(),
        bytes[index] < 0x80,
    ensures
        is_char_boundary(bytes, index + 1),
{
    if index + 1 < bytes.len() {
        assert(!is_continuation_byte(bytes[index]));
        assert(is_char_boundary(bytes, index));
        let tail = bytes.subrange(index, bytes.len() as int);
        assert(valid_utf8(tail));
        assert(tail[0] == bytes[index]);
        let rest = pop_first_scalar(tail);
        assert(rest =~= bytes.subrange(index + 1, bytes.len() as int));
        assert(valid_utf8(rest));
        assert(is_char_boundary(rest, 0));
        assert(rest[0] == bytes[index + 1]);
        assert(!is_continuation_byte(rest[0]));
    }
}

pub proof fn lemma_cut_boundary(bytes: Seq<u8>, at: int)
    requires
        valid_utf8(bytes),
        cut(bytes, at),
    ensures
        is_char_boundary(bytes, at),
{
    if 0 < at < bytes.len() {
        lemma_after_ascii(bytes, at - 1);
    }
}

pub proof fn lemma_push_block(bytes: Seq<u8>, blocks: Seq<Block>, block: Block)
    requires
        block.length > 0,
        is_char_boundary(bytes, covered(blocks) + block.length),
        well_cut(bytes, blocks),
    ensures
        covered(blocks.push(block)) == covered(blocks) + block.length,
        well_cut(bytes, blocks.push(block)),
{
    let longer = blocks.push(block);
    assert(longer.drop_last() =~= blocks);
    assert forall|index: int| 0 <= index < longer.len() implies #[trigger] longer[index].length > 0 by {
        if index < blocks.len() {
            assert(longer[index] == blocks[index]);
        }
    }
    assert forall|count: int| 0 <= count <= longer.len() implies is_char_boundary(
        bytes,
        #[trigger] covered(longer.take(count)),
    ) by {
        if count <= blocks.len() {
            assert(longer.take(count) =~= blocks.take(count));
        } else {
            assert(longer.take(count) =~= longer);
        }
    }
}

}
