use vstd::prelude::*;

#[cfg(verus_only)]
use crate::utf8::is_continuation;
use crate::utf8::is_continuation_byte;

#[cfg(test)]
mod tests;

verus! {

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unit {
    LineFeed,
    Char,
}

pub open spec fn starts_unit(unit: Unit, byte: u8) -> bool {
    match unit {
        Unit::LineFeed => byte == 10u8,
        Unit::Char => !is_continuation(byte),
    }
}

fn is_unit_start(unit: Unit, byte: u8) -> (result: bool)
    ensures
        result == starts_unit(unit, byte),
{
    match unit {
        Unit::LineFeed => byte == 10,
        Unit::Char => !is_continuation_byte(byte),
    }
}

pub open spec fn units(unit: Unit, bytes: Seq<u8>) -> nat
    decreases bytes.len(),
{
    if bytes.len() == 0 {
        0
    } else {
        units(unit, bytes.drop_last()) + if starts_unit(unit, bytes.last()) {
            1nat
        } else {
            0nat
        }
    }
}

pub proof fn lemma_units_take(unit: Unit, bytes: Seq<u8>, count: int)
    requires
        0 <= count < bytes.len(),
    ensures
        units(unit, bytes.take(count + 1)) == units(unit, bytes.take(count)) + if starts_unit(
            unit,
            bytes[count],
        ) {
            1nat
        } else {
            0nat
        },
{
    assert(bytes.take(count + 1).drop_last() =~= bytes.take(count));
}

pub proof fn lemma_units_concat(unit: Unit, left: Seq<u8>, right: Seq<u8>)
    ensures
        units(unit, left + right) == units(unit, left) + units(unit, right),
    decreases right.len(),
{
    if right.len() == 0 {
        assert(left + right =~= left);
    } else {
        assert((left + right).drop_last() =~= left + right.drop_last());
        lemma_units_concat(unit, left, right.drop_last());
    }
}

pub proof fn lemma_units_bound(unit: Unit, bytes: Seq<u8>)
    ensures
        units(unit, bytes) <= bytes.len(),
    decreases bytes.len(),
{
    if bytes.len() > 0 {
        lemma_units_bound(unit, bytes.drop_last());
    }
}

pub proof fn lemma_units_split(unit: Unit, bytes: Seq<u8>, low: int, high: int)
    requires
        0 <= low <= high <= bytes.len(),
    ensures
        units(unit, bytes.take(high)) == units(unit, bytes.take(low)) + units(
            unit,
            bytes.subrange(low, high),
        ),
{
    assert(bytes.take(high) =~= bytes.take(low) + bytes.subrange(low, high));
    lemma_units_concat(unit, bytes.take(low), bytes.subrange(low, high));
}

pub proof fn lemma_units_grow(unit: Unit, bytes: Seq<u8>, low: int, high: int)
    requires
        0 <= low < high <= bytes.len(),
        starts_unit(unit, bytes[low]),
    ensures
        units(unit, bytes.take(low)) < units(unit, bytes.take(high)),
{
    lemma_units_take(unit, bytes, low);
    lemma_units_split(unit, bytes, low + 1, high);
}

#[must_use]
pub fn count_units(bytes: &[u8], end: usize, unit: Unit) -> (result: usize)
    ensures
        result == units(unit, bytes@.take(if end < bytes@.len() { end as int } else { bytes@.len() as int })),
{
    let stop = if end < bytes.len() {
        end
    } else {
        bytes.len()
    };
    let mut count: usize = 0;
    let mut index: usize = 0;
    while index < stop
        invariant
            stop <= bytes@.len(),
            index <= stop,
            count == units(unit, bytes@.take(index as int)),
            count <= index,
        decreases stop - index,
    {
        proof {
            lemma_units_take(unit, bytes@, index as int);
        }
        if is_unit_start(unit, bytes[index]) {
            count += 1;
        }
        index += 1;
    }
    count
}

pub fn find_unit(bytes: &[u8], number: usize, unit: Unit) -> (result: Result<usize, usize>)
    ensures
        match result {
            Ok(at) => at < bytes@.len() && starts_unit(unit, bytes@[at as int]) && units(
                unit,
                bytes@.take(at as int),
            ) == number,
            Err(count) => count == units(unit, bytes@) && count <= number,
        },
{
    let mut seen: usize = 0;
    let mut index: usize = 0;
    while index < bytes.len()
        invariant
            index <= bytes@.len(),
            seen == units(unit, bytes@.take(index as int)),
            seen <= number,
        decreases bytes@.len() - index,
    {
        proof {
            lemma_units_take(unit, bytes@, index as int);
        }
        if is_unit_start(unit, bytes[index]) {
            if seen == number {
                return Ok(index);
            }
            seen += 1;
        }
        index += 1;
    }
    proof {
        assert(bytes@.take(index as int) =~= bytes@);
    }
    Err(seen)
}

}
