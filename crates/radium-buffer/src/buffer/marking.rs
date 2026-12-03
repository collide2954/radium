use vstd::prelude::*;

use super::Buffer;
use radium_text::span::Span;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

impl Buffer {
    pub fn set_mark(&mut self)
        ensures
            final(self).spec_text() == old(self).spec_text(),
            final(self).spec_point() == old(self).spec_point(),
            final(self).spec_mark() == Some(old(self).spec_point()),
            final(self).spec_active(),
    {
        proof {
            use_type_invariant(&*self);
        }
        self.goal = None;
        self.mark = Some(self.point);
        self.active = true;
    }

    pub fn mark_whole_buffer(&mut self)
        ensures
            final(self).spec_text() == old(self).spec_text(),
            final(self).spec_point() == 0,
            final(self).spec_mark() == Some(old(self).spec_text().len() as int),
            final(self).spec_active(),
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        self.goal = None;
        self.mark = Some(self.document.rope().len());
        self.point = 0;
        self.active = true;
    }

    pub fn deactivate_mark(&mut self)
        ensures
            final(self).spec_text() == old(self).spec_text(),
            final(self).spec_point() == old(self).spec_point(),
            final(self).spec_mark() == old(self).spec_mark(),
            !final(self).spec_active(),
    {
        proof {
            use_type_invariant(&*self);
        }
        self.active = false;
    }

    #[must_use]
    pub fn active(&self) -> (result: bool)
        ensures
            result == self.spec_active(),
    {
        self.active
    }

    pub fn exchange_point_and_mark(&mut self) -> (result: bool)
        ensures
            final(self).spec_text() == old(self).spec_text(),
            match old(self).spec_mark() {
                Some(mark) => result && final(self).spec_point() == mark && final(self).spec_mark()
                    == Some(old(self).spec_point()) && final(self).spec_active(),
                None => !result && final(self).spec_point() == old(self).spec_point()
                    && final(self).spec_mark() == None::<int>,
            },
    {
        proof {
            use_type_invariant(&*self);
        }
        self.goal = None;
        let Some(mark) = self.mark else {
            return false;
        };
        self.mark = Some(self.point);
        self.point = mark;
        self.active = true;
        true
    }

    #[must_use]
    pub fn region(&self) -> (result: Option<Span>)
        ensures
            match result {
                Some(span) => match self.spec_mark() {
                    Some(mark) => {
                        &&& span.spec_start() == if mark < self.spec_point() {
                            mark
                        } else {
                            self.spec_point()
                        }
                        &&& span.spec_end() == if mark < self.spec_point() {
                            self.spec_point()
                        } else {
                            mark
                        }
                    },
                    None => false,
                },
                None => self.spec_mark() == None::<int>,
            },
    {
        let mark = self.mark?;
        if mark < self.point {
            Span::new(mark, self.point)
        } else {
            Span::new(self.point, mark)
        }
    }

    pub fn goto(&mut self, offset: usize) -> (result: bool)
        ensures
            final(self).spec_text() == old(self).spec_text(),
            final(self).spec_mark() == old(self).spec_mark(),
            result ==> final(self).spec_point() == offset,
            !result ==> final(self).spec_point() == old(self).spec_point(),
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let rope = self.document.rope();
        if offset > rope.len() || !rope.is_char_boundary(offset) {
            return false;
        }
        self.goal = None;
        self.point = offset;
        true
    }
}

}
