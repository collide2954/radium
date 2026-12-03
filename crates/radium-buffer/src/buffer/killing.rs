use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;
#[cfg(verus_only)]
use vstd::utf8::{encode_utf8, is_char_boundary, valid_utf8};

#[cfg(verus_only)]
use radium_text::splice::lemma_splice_valid;

use super::Buffer;
use crate::kill_ring::KillRing;
use radium_text::rope::byte_length;
use radium_text::span::Span;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

impl Buffer {
    #[allow(
        clippy::unwrap_or_default,
        reason = "an explicit default keeps the Verus proof simple"
    )]
    fn kill(&mut self, start: usize, end: usize) -> (result: String)
        requires
            start <= end <= old(self).spec_text().len(),
            is_char_boundary(old(self).spec_text(), start as int),
            is_char_boundary(old(self).spec_text(), end as int),
        ensures
            encode_utf8(result@) == old(self).spec_text().subrange(start as int, end as int),
            final(self).spec_text() == old(self).spec_text().take(start as int) + old(
                self,
            ).spec_text().skip(end as int),
    {
        let span = Span::new(start, end).unwrap_or(Span::empty(start));
        let removed = self.document.rope().slice(span).unwrap_or(String::new());
        self.delete(start, end);
        removed
    }

    pub fn kill_region(&mut self) -> (result: Option<String>)
        ensures
            match result {
                Some(text) => match old(self).spec_mark() {
                    Some(mark) => final(self).spec_text().len() + encode_utf8(text@).len() == old(
                        self,
                    ).spec_text().len(),
                    None => false,
                },
                None => old(self).spec_mark() == None::<int> && *final(self) == *old(self),
            },
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let span = self.region()?;
        Some(self.kill(span.start(), span.end()))
    }

    #[must_use]
    pub fn copy_region(&self) -> (result: Option<String>)
        ensures
            match result {
                Some(text) => match self.spec_mark() {
                    Some(mark) => encode_utf8(text@) == self.spec_text().subrange(
                        if mark < self.spec_point() {
                            mark
                        } else {
                            self.spec_point()
                        },
                        if mark < self.spec_point() {
                            self.spec_point()
                        } else {
                            mark
                        },
                    ),
                    None => false,
                },
                None => self.spec_mark() == None::<int>,
            },
    {
        proof {
            use_type_invariant(self);
            self.lemma_placed();
        }
        let span = self.region()?;
        self.document.rope().slice(span).ok()
    }

    pub fn kill_line(&mut self) -> (result: Option<String>)
        ensures
            match result {
                Some(text) => final(self).spec_text().len() + encode_utf8(text@).len() == old(
                    self,
                ).spec_text().len() && encode_utf8(text@).len() > 0,
                None => old(self).spec_point() == old(self).spec_text().len() && *final(self)
                    == *old(self),
            },
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let point = self.point;
        let mut end = self.line_end();
        if end == point {
            end = self.document.rope().next_boundary(point)?;
        }
        Some(self.kill(point, end))
    }

    pub fn kill_word(&mut self) -> (result: Option<String>)
        ensures
            match result {
                Some(text) => final(self).spec_text().len() + encode_utf8(text@).len() == old(
                    self,
                ).spec_text().len() && encode_utf8(text@).len() > 0,
                None => *final(self) == *old(self),
            },
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let point = self.point;
        let end = self.word_end();
        if end == point || !self.document.rope().is_char_boundary(end) {
            return None;
        }
        Some(self.kill(point, end))
    }

    pub fn backward_kill_word(&mut self) -> (result: Option<String>)
        ensures
            match result {
                Some(text) => final(self).spec_text().len() + encode_utf8(text@).len() == old(
                    self,
                ).spec_text().len() && encode_utf8(text@).len() > 0,
                None => *final(self) == *old(self),
            },
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let point = self.point;
        let start = self.word_start();
        if start == point || !self.document.rope().is_char_boundary(start) {
            return None;
        }
        Some(self.kill(start, point))
    }

    pub fn kill_span(&mut self, start: usize, end: usize) -> (result: Option<String>)
        ensures
            match result {
                Some(text) => final(self).spec_text().len() + encode_utf8(text@).len() == old(
                    self,
                ).spec_text().len() && encode_utf8(text@).len() > 0,
                None => *final(self) == *old(self),
            },
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let rope = self.document.rope();
        if start >= end || end > rope.len() || !rope.is_char_boundary(start)
            || !rope.is_char_boundary(end) {
            return None;
        }
        Some(self.kill(start, end))
    }

    pub fn yank(&mut self, ring: &KillRing) -> (result: bool)
        ensures
            result ==> ring.spec_current() is Some,
            result ==> final(self).spec_mark() == Some(old(self).spec_point()),
            !result ==> *final(self) == *old(self),
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let Some(text) = ring.current() else {
            return false;
        };
        let start = self.point;
        let ghost before = self.spec_text();
        if self.insert(text).is_err() {
            return false;
        }
        proof {
            use_type_invariant(&*self);
            assert(valid_utf8(encode_utf8(text@)));
            lemma_splice_valid(before, start as int, start as int, text.spec_bytes());
        }
        self.mark = Some(start);
        true
    }

    pub fn yank_pop(&mut self, ring: &mut KillRing) -> (result: bool)
        ensures
            result ==> final(self).spec_mark() is Some,
            old(self).spec_mark() is None ==> !result && *final(self) == *old(self),
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let Some(span) = self.region() else {
            return false;
        };
        let start = span.start();
        let end = span.end();
        let Some(text) = ring.rotate(1) else {
            return false;
        };
        let ghost before = self.spec_text();
        if self.replace(start, end, text).is_err() {
            return false;
        }
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
            assert(valid_utf8(encode_utf8(text@)));
            lemma_splice_valid(before, start as int, end as int, text.spec_bytes());
        }
        self.mark = Some(start);
        self.point = start + byte_length(text);
        true
    }
}

}
