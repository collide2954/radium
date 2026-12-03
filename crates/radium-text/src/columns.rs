use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::utf8::{is_char_boundary, is_continuation_byte, valid_utf8};

#[cfg(verus_only)]
use crate::units::{Unit, lemma_units_grow, lemma_units_split, lemma_units_take, units};

verus! {

broadcast use vstd::utf8::group_utf8_lib;

pub open spec fn starts_line(bytes: Seq<u8>, start: int) -> bool {
    0 <= start <= bytes.len() && (start == 0 || bytes[start - 1] == 10u8)
}

pub open spec fn line_start_of(bytes: Seq<u8>, offset: int) -> int
    decreases offset,
{
    if offset <= 0 || offset > bytes.len() {
        0
    } else if bytes[offset - 1] == 10u8 {
        offset
    } else {
        line_start_of(bytes, offset - 1)
    }
}

pub proof fn lemma_line_start_of(bytes: Seq<u8>, offset: int)
    requires
        0 <= offset <= bytes.len(),
    ensures
        starts_line(bytes, line_start_of(bytes, offset)),
        line_start_of(bytes, offset) <= offset,
        units(Unit::LineFeed, bytes.take(line_start_of(bytes, offset))) == units(
            Unit::LineFeed,
            bytes.take(offset),
        ),
    decreases offset,
{
    if offset > 0 && bytes[offset - 1] != 10u8 {
        lemma_line_start_of(bytes, offset - 1);
        lemma_units_take(Unit::LineFeed, bytes, offset - 1);
    }
}

pub proof fn lemma_same_line_start(bytes: Seq<u8>, first: int, second: int)
    requires
        starts_line(bytes, first),
        starts_line(bytes, second),
        first <= second,
        units(Unit::LineFeed, bytes.take(first)) == units(Unit::LineFeed, bytes.take(second)),
    ensures
        first == second,
{
    if first < second {
        lemma_units_split(Unit::LineFeed, bytes, first, second - 1);
        lemma_units_take(Unit::LineFeed, bytes, second - 1);
    }
}

pub proof fn lemma_same_char(bytes: Seq<u8>, first: int, second: int)
    requires
        valid_utf8(bytes),
        is_char_boundary(bytes, first),
        is_char_boundary(bytes, second),
        first <= second,
        units(Unit::Char, bytes.take(first)) == units(Unit::Char, bytes.take(second)),
    ensures
        first == second,
{
    if first < second {
        assert(!is_continuation_byte(bytes[first]));
        lemma_units_grow(Unit::Char, bytes, first, second);
    }
}

pub proof fn lemma_line_of_offset(bytes: Seq<u8>, start: int, offset: int)
    requires
        starts_line(bytes, start),
        0 <= offset <= bytes.len(),
        units(Unit::LineFeed, bytes.take(start)) == units(Unit::LineFeed, bytes.take(offset)),
    ensures
        line_start_of(bytes, offset) == start,
        start <= offset,
        units(Unit::Char, bytes.take(offset)) == units(Unit::Char, bytes.take(start)) + units(
            Unit::Char,
            bytes.subrange(start, offset),
        ),
{
    let found = line_start_of(bytes, offset);
    lemma_line_start_of(bytes, offset);
    if found <= start {
        lemma_same_line_start(bytes, found, start);
    } else {
        lemma_same_line_start(bytes, start, found);
    }
    lemma_units_split(Unit::Char, bytes, start, offset);
}

}
