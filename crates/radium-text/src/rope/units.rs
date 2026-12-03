use vstd::prelude::*;

#[cfg(verus_only)]
use super::joined::{
    chunk_bytes, joined, lemma_joined_around, lemma_joined_take, lemma_prefix_within,
    lemma_split_inside,
};
#[cfg(verus_only)]
use crate::units::{lemma_units_bound, lemma_units_concat, lemma_units_take, starts_unit, units};

use super::Rope;
use crate::units::{Unit, count_units, find_unit};

verus! {

proof fn lemma_unit_found(unit: Unit, chunks: Seq<String>, index: int, at: int, number: nat)
    requires
        0 <= index < chunks.len(),
        0 <= at < chunk_bytes(chunks[index]).len(),
        starts_unit(unit, chunk_bytes(chunks[index])[at]),
        units(unit, chunk_bytes(chunks[index]).take(at)) == number,
    ensures
        joined(chunks.take(index)).len() + at < joined(chunks).len(),
        units(unit, joined(chunks).take(joined(chunks.take(index)).len() + at)) == units(
            unit,
            joined(chunks.take(index)),
        ) + number,
        joined(chunks)[joined(chunks.take(index)).len() + at] == chunk_bytes(chunks[index])[at],
{
    let piece = chunk_bytes(chunks[index]);
    let prefix = joined(chunks.take(index));
    lemma_split_inside(chunks, index, at);
    lemma_split_inside(chunks, index, at + 1);
    lemma_joined_around(chunks, index);
    lemma_units_concat(unit, prefix, piece.take(at));
    let start = prefix.len() + at + 1;
    assert(joined(chunks).take(start)[start - 1] == joined(chunks)[start - 1]);
    assert((prefix + piece.take(at + 1))[start - 1] == piece.take(at + 1)[at]);
}

impl Rope {
    fn chunk_units(&self, index: usize, unit: Unit) -> (result: usize)
        requires
            index < self.chunks@.len(),
        ensures
            result == units(unit, chunk_bytes(self.chunks@[index as int])),
    {
        let bytes = self.chunk_slice(index);
        let result = count_units(bytes, bytes.len(), unit);
        proof {
            assert(bytes@.take(bytes@.len() as int) =~= bytes@);
        }
        result
    }

    fn units_before(&self, count: usize, unit: Unit) -> (result: usize)
        requires
            count <= self.chunks@.len(),
        ensures
            result == units(unit, joined(self.chunks@.take(count as int))),
    {
        proof {
            use_type_invariant(self);
        }
        let ghost chunks = self.chunks@;
        let mut total: usize = 0;
        let mut index: usize = 0;
        while index < count
            invariant
                count <= chunks.len(),
                chunks == self.chunks@,
                index <= count,
                total == units(unit, joined(chunks.take(index as int))),
                joined(chunks).len() <= usize::MAX,
            decreases count - index,
        {
            proof {
                lemma_joined_take(chunks, index as int);
                lemma_units_concat(
                    unit,
                    joined(chunks.take(index as int)),
                    chunk_bytes(chunks[index as int]),
                );
                lemma_units_bound(unit, joined(chunks.take(index + 1)));
                lemma_prefix_within(chunks, index + 1);
            }
            total += self.chunk_units(index, unit);
            index += 1;
        }
        total
    }

    pub(crate) fn units_to(&self, offset: usize, unit: Unit) -> (result: usize)
        requires
            offset <= self.spec_bytes().len(),
        ensures
            result == units(unit, self.spec_bytes().take(offset as int)),
    {
        let (index, inner) = self.locate(offset);
        let before = self.units_before(index, unit);
        let ghost chunks = self.chunks@;
        if index == self.chunks.len() {
            proof {
                assert(chunks.take(index as int) =~= chunks);
                assert(joined(chunks).take(offset as int) =~= joined(chunks));
            }
            return before;
        }
        let bytes = self.chunk_slice(index);
        let inside = count_units(bytes, inner, unit);
        proof {
            lemma_split_inside(chunks, index as int, inner as int);
            lemma_units_concat(
                unit,
                joined(chunks.take(index as int)),
                chunk_bytes(chunks[index as int]).take(inner as int),
            );
            lemma_units_bound(unit, joined(chunks).take(offset as int));
        }
        before + inside
    }

    pub(crate) fn find_start(&self, number: usize, unit: Unit) -> (result: Option<usize>)
        ensures
            match result {
                Some(at) => at < self.spec_bytes().len() && starts_unit(
                    unit,
                    self.spec_bytes()[at as int],
                ) && units(unit, self.spec_bytes().take(at as int)) == number,
                None => units(unit, self.spec_bytes()) <= number,
            },
    {
        proof {
            use_type_invariant(self);
        }
        let ghost chunks = self.chunks@;
        let mut seen: usize = 0;
        let mut before: usize = 0;
        let mut index: usize = 0;
        while index < self.chunks.len()
            invariant
                chunks == self.chunks@,
                index <= chunks.len(),
                seen == units(unit, joined(chunks.take(index as int))),
                before == joined(chunks.take(index as int)).len(),
                seen <= number,
                joined(chunks).len() <= usize::MAX,
            decreases chunks.len() - index,
        {
            let bytes = self.chunk_slice(index);
            proof {
                lemma_joined_take(chunks, index as int);
                lemma_prefix_within(chunks, index + 1);
            }
            match find_unit(bytes, number - seen, unit) {
                Ok(at) => {
                    proof {
                        lemma_unit_found(unit, chunks, index as int, at as int, (number - seen) as nat);
                    }
                    return Some(before + at);
                },
                Err(count) => {
                    proof {
                        assert(bytes@.take(bytes@.len() as int) =~= bytes@);
                        lemma_units_concat(unit, joined(chunks.take(index as int)), bytes@);
                    }
                    seen += count;
                    before += bytes.len();
                    index += 1;
                },
            }
        }
        proof {
            assert(chunks.take(index as int) =~= chunks);
        }
        None
    }
}

}
