use vstd::prelude::*;

#[cfg(verus_only)]
use crate::units::{lemma_units_take, units};

use super::Rope;
use crate::units::Unit;

#[cfg(test)]
mod tests;

verus! {

impl Rope {
    #[must_use]
    pub fn last_line(&self) -> (result: usize)
        ensures
            result == units(Unit::LineFeed, self.spec_bytes()),
    {
        proof {
            assert(self.spec_bytes().take(self.spec_bytes().len() as int) =~= self.spec_bytes());
        }
        self.units_to(self.len(), Unit::LineFeed)
    }

    #[must_use]
    pub fn line_of(&self, offset: usize) -> (result: Option<usize>)
        ensures
            match result {
                Some(line) => offset <= self.spec_bytes().len() && line == units(
                    Unit::LineFeed,
                    self.spec_bytes().take(offset as int),
                ),
                None => offset > self.spec_bytes().len(),
            },
    {
        if offset > self.len() {
            return None;
        }
        Some(self.units_to(offset, Unit::LineFeed))
    }

    #[must_use]
    pub fn line_start(&self, line: usize) -> (result: Option<usize>)
        ensures
            match result {
                Some(start) => start <= self.spec_bytes().len() && units(
                    Unit::LineFeed,
                    self.spec_bytes().take(start as int),
                ) == line && (start == 0 || self.spec_bytes()[start - 1] == 10u8),
                None => line > units(Unit::LineFeed, self.spec_bytes()),
            },
    {
        if line == 0 {
            return Some(0);
        }
        let at = self.find_start(line - 1, Unit::LineFeed)?;
        proof {
            self.lemma_fits();
            lemma_units_take(Unit::LineFeed, self.spec_bytes(), at as int);
        }
        Some(at + 1)
    }
}

}
