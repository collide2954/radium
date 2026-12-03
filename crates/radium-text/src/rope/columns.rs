use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::utf8::{is_char_boundary, is_continuation_byte, valid_utf8};

#[cfg(verus_only)]
use crate::columns::{lemma_line_of_offset, lemma_same_char, line_start_of, starts_line};
#[cfg(verus_only)]
use crate::units::{lemma_units_bound, lemma_units_split, units};

use super::Rope;
use crate::units::Unit;

#[cfg(test)]
mod tests;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

pub open spec fn column_at(bytes: Seq<u8>, offset: int) -> nat {
    units(Unit::Char, bytes.subrange(line_start_of(bytes, offset), offset))
}

pub open spec fn has_column(bytes: Seq<u8>, at: int, line: int, column: int) -> bool {
    &&& is_char_boundary(bytes, at)
    &&& units(Unit::LineFeed, bytes.take(at)) == line
    &&& column_at(bytes, at) == column
}

proof fn lemma_no_line(bytes: Seq<u8>, line: int, column: int)
    requires
        valid_utf8(bytes),
        line > units(Unit::LineFeed, bytes),
    ensures
        forall|at: int| #[trigger] has_column(bytes, at, line, column) ==> false,
{
    assert forall|at: int| #[trigger] has_column(bytes, at, line, column) implies false by {
        lemma_units_split(Unit::LineFeed, bytes, at, bytes.len() as int);
        assert(bytes.take(bytes.len() as int) =~= bytes);
    }
}

proof fn lemma_no_column(bytes: Seq<u8>, start: int, line: int, column: int, found: int)
    requires
        valid_utf8(bytes),
        starts_line(bytes, start),
        units(Unit::LineFeed, bytes.take(start)) == line,
        units(Unit::Char, bytes.take(start)) + column > units(Unit::Char, bytes) || (
        is_char_boundary(bytes, found) && units(Unit::Char, bytes.take(found)) == units(
            Unit::Char,
            bytes.take(start),
        ) + column && units(Unit::LineFeed, bytes.take(found)) != line),
    ensures
        forall|at: int| #[trigger] has_column(bytes, at, line, column) ==> false,
{
    assert forall|at: int| #[trigger] has_column(bytes, at, line, column) implies false by {
        lemma_line_of_offset(bytes, start, at);
        lemma_units_split(Unit::Char, bytes, at, bytes.len() as int);
        assert(bytes.take(bytes.len() as int) =~= bytes);
        if at <= found {
            lemma_same_char(bytes, at, found);
        } else {
            lemma_same_char(bytes, found, at);
        }
    }
}

impl Rope {
    #[must_use]
    pub fn column_of(&self, offset: usize) -> (result: Option<usize>)
        ensures
            match result {
                Some(column) => is_char_boundary(self.spec_bytes(), offset as int) && column
                    == column_at(self.spec_bytes(), offset as int),
                None => !is_char_boundary(self.spec_bytes(), offset as int),
            },
    {
        proof {
            self.lemma_valid();
        }
        let line = self.line_of(offset)?;
        if !self.is_char_boundary(offset) {
            return None;
        }
        proof {
            let bytes = self.spec_bytes();
            lemma_units_split(Unit::LineFeed, bytes, offset as int, bytes.len() as int);
            assert(bytes.take(bytes.len() as int) =~= bytes);
        }
        let start = self.line_start(line)?;
        proof {
            lemma_line_of_offset(self.spec_bytes(), start as int, offset as int);
        }
        Some(self.units_to(offset, Unit::Char) - self.units_to(start, Unit::Char))
    }

    #[must_use]
    pub fn offset_of_column(&self, line: usize, column: usize) -> (result: Option<usize>)
        ensures
            match result {
                Some(at) => has_column(self.spec_bytes(), at as int, line as int, column as int),
                None => forall|at: int| #[trigger]
                    has_column(self.spec_bytes(), at, line as int, column as int) ==> false,
            },
    {
        proof {
            self.lemma_valid();
            self.lemma_fits();
        }
        let ghost bytes = self.spec_bytes();
        let Some(start) = self.line_start(line) else {
            proof {
                lemma_no_line(bytes, line as int, column as int);
            }
            return None;
        };
        let base = self.units_to(start, Unit::Char);
        let Some(target) = base.checked_add(column) else {
            proof {
                lemma_units_bound(Unit::Char, bytes);
                lemma_no_column(bytes, start as int, line as int, column as int, 0);
            }
            return None;
        };
        let at = self.find_start(target, Unit::Char).unwrap_or(self.len());
        if self.units_to(at, Unit::Char) != target {
            proof {
                assert(bytes.take(bytes.len() as int) =~= bytes);
                lemma_no_column(bytes, start as int, line as int, column as int, 0);
            }
            return None;
        }
        proof {
            assert(bytes.take(bytes.len() as int) =~= bytes);
            if at < bytes.len() {
                assert(!is_continuation_byte(bytes[at as int]));
            }
        }
        if self.units_to(at, Unit::LineFeed) != line {
            proof {
                lemma_no_column(bytes, start as int, line as int, column as int, at as int);
            }
            return None;
        }
        proof {
            lemma_line_of_offset(bytes, start as int, at as int);
        }
        Some(at)
    }
}

}
