use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::utf8::{is_char_boundary, is_continuation_byte, valid_utf8, valid_utf8_split};

#[cfg(verus_only)]
use crate::rope::spliced;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

pub proof fn lemma_boundary_at_join(left: Seq<u8>, right: Seq<u8>)
    requires
        valid_utf8(left),
        valid_utf8(right),
    ensures
        valid_utf8(left + right),
        is_char_boundary(left + right, left.len() as int),
{
    let whole = left + right;
    if right.len() == 0 {
        assert(whole =~= left);
    } else if left.len() > 0 {
        assert(is_char_boundary(right, 0));
        assert(!is_continuation_byte(right[0]));
        assert(whole[left.len() as int] == right[0]);
        assert(!is_continuation_byte(whole[left.len() as int]));
    }
}

pub proof fn lemma_splice_valid(before: Seq<u8>, start: int, end: int, inserted: Seq<u8>)
    requires
        valid_utf8(before),
        valid_utf8(inserted),
        0 <= start <= end <= before.len(),
        is_char_boundary(before, start),
        is_char_boundary(before, end),
    ensures
        valid_utf8(spliced(before, start, end, inserted)),
        is_char_boundary(spliced(before, start, end, inserted), start),
        is_char_boundary(spliced(before, start, end, inserted), start + inserted.len()),
{
    let head = before.take(start);
    let tail = before.skip(end);
    valid_utf8_split(before, start);
    valid_utf8_split(before, end);
    lemma_boundary_at_join(inserted, tail);
    lemma_boundary_at_join(head, inserted + tail);
    lemma_boundary_at_join(head, inserted);
    lemma_boundary_at_join(head + inserted, tail);
    assert(head + (inserted + tail) =~= spliced(before, start, end, inserted));
    assert(head + inserted + tail =~= spliced(before, start, end, inserted));
}

pub open spec fn moved(offset: int, start: int, end: int, inserted: int) -> int {
    if offset <= start {
        offset
    } else if offset < end {
        start
    } else {
        offset - (end - start) + inserted
    }
}

pub proof fn lemma_moved_boundary(
    before: Seq<u8>,
    start: int,
    end: int,
    inserted: Seq<u8>,
    offset: int,
)
    requires
        valid_utf8(before),
        valid_utf8(inserted),
        0 <= start <= end <= before.len(),
        is_char_boundary(before, start),
        is_char_boundary(before, end),
        0 <= offset <= before.len(),
        is_char_boundary(before, offset),
    ensures
        0 <= moved(offset, start, end, inserted.len() as int) <= spliced(
            before,
            start,
            end,
            inserted,
        ).len(),
        is_char_boundary(
            spliced(before, start, end, inserted),
            moved(offset, start, end, inserted.len() as int),
        ),
{
    let after = spliced(before, start, end, inserted);
    let target = moved(offset, start, end, inserted.len() as int);
    lemma_splice_valid(before, start, end, inserted);
    if offset == 0 || offset == start || offset == end || (start < offset && offset < end) {
        assert(is_char_boundary(after, target));
    } else if offset == before.len() {
        assert(target == after.len());
        assert(is_char_boundary(after, after.len() as int));
    } else {
        assert(after[target] == before[offset]);
        assert(is_char_boundary(before, offset) <==> !is_continuation_byte(before[offset]));
        assert(is_char_boundary(after, target) <==> !is_continuation_byte(after[target]));
    }
}

}
