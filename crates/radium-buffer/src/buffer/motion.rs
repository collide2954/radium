use vstd::prelude::*;

#[cfg(verus_only)]
use radium_text::units::{Unit, lemma_units_grow, lemma_units_split, units};
#[cfg(verus_only)]
use vstd::utf8::is_continuation_byte;

#[cfg(verus_only)]
use super::placed;

use super::Buffer;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

impl Buffer {
    pub open spec fn kept(&self, before: &Buffer) -> bool {
        &&& self.spec_text() == before.spec_text()
        &&& self.spec_mark() == before.spec_mark()
    }

    fn line(&self) -> (result: usize)
        ensures
            result == units(Unit::LineFeed, self.spec_text().take(self.spec_point())),
    {
        proof {
            self.lemma_placed();
        }
        self.document.rope().line_of(self.point).unwrap_or(0)
    }

    pub fn forward_char(&mut self) -> (result: bool)
        ensures
            final(self).kept(old(self)),
            result ==> old(self).spec_point() < final(self).spec_point(),
            !result ==> final(self).spec_point() == old(self).spec_point()
                == old(self).spec_text().len(),
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        self.goal = None;
        match self.document.rope().next_boundary(self.point) {
            Some(next) => {
                self.point = next;
                true
            },
            None => false,
        }
    }

    pub fn backward_char(&mut self) -> (result: bool)
        ensures
            final(self).kept(old(self)),
            result ==> final(self).spec_point() < old(self).spec_point(),
            !result ==> final(self).spec_point() == old(self).spec_point() == 0,
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        self.goal = None;
        if self.point == 0 {
            return false;
        }
        self.point = self.document.rope().floor_boundary(self.point - 1);
        true
    }

    pub fn beginning_of_line(&mut self)
        ensures
            final(self).kept(old(self)),
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        self.goal = None;
        let line = self.line();
        self.point = self.document.rope().offset_of_column(line, 0).unwrap_or(self.point);
    }

    pub fn end_of_line(&mut self)
        ensures
            final(self).kept(old(self)),
            old(self).spec_point() <= final(self).spec_point(),
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        self.goal = None;
        self.point = self.line_end();
    }

    pub(super) fn line_end(&self) -> (result: usize)
        ensures
            self.spec_point() <= result <= self.spec_text().len(),
            placed(self.spec_text(), result as int),
            result == self.spec_text().len() || self.spec_text()[result as int] == 10u8,
    {
        proof {
            use_type_invariant(self);
            self.lemma_placed();
        }
        let line = self.line();
        let rope = self.document.rope();
        let found = rope.line_end(line);
        proof {
            let text = self.spec_text();
            lemma_units_split(Unit::LineFeed, text, self.point as int, text.len() as int);
            assert(text.take(text.len() as int) =~= text);
            if let Some(end) = found {
                if end < self.point {
                    lemma_units_grow(Unit::LineFeed, text, end as int, self.point as int);
                }
                if end < text.len() {
                    assert(!is_continuation_byte(text[end as int]));
                }
            }
        }
        found.unwrap_or(rope.len())
    }

    pub fn beginning_of_buffer(&mut self)
        ensures
            final(self).spec_text() == old(self).spec_text(),
            final(self).spec_point() == 0,
            final(self).spec_mark() == Some(old(self).spec_point()),
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        self.goal = None;
        self.mark = Some(self.point);
        self.point = 0;
    }

    pub fn end_of_buffer(&mut self)
        ensures
            final(self).spec_text() == old(self).spec_text(),
            final(self).spec_point() == final(self).spec_text().len(),
            final(self).spec_mark() == Some(old(self).spec_point()),
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        self.goal = None;
        self.mark = Some(self.point);
        self.point = self.document.rope().len();
    }

    pub fn next_line(&mut self) -> (result: bool)
        ensures
            final(self).kept(old(self)),
            !result ==> final(self).spec_point() == old(self).spec_point(),
    {
        let line = self.line();
        if line >= self.document.rope().last_line() {
            return false;
        }
        self.vertical(line + 1)
    }

    pub fn previous_line(&mut self) -> (result: bool)
        ensures
            final(self).kept(old(self)),
            !result ==> final(self).spec_point() == old(self).spec_point(),
    {
        let line = self.line();
        if line == 0 {
            return false;
        }
        self.vertical(line - 1)
    }

    fn vertical(&mut self, line: usize) -> (result: bool)
        ensures
            final(self).kept(old(self)),
            !result ==> final(self).spec_point() == old(self).spec_point(),
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let rope = self.document.rope();
        let goal = match self.goal {
            Some(goal) => goal,
            None => rope.column_of(self.point).unwrap_or(0),
        };
        self.goal = Some(goal);
        if let Some(at) = rope.offset_of_column(line, goal) {
            self.point = at;
            return true;
        }
        let Some(end) = rope.line_end(line) else {
            return false;
        };
        proof {
            if end < rope.spec_bytes().len() {
                assert(!is_continuation_byte(rope.spec_bytes()[end as int]));
            }
        }
        self.point = end;
        true
    }
}

}
