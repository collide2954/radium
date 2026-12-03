use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;
#[cfg(verus_only)]
use vstd::utf8::{encode_utf8, is_char_boundary, valid_utf8};

#[cfg(verus_only)]
use radium_text::rope::spliced;
#[cfg(verus_only)]
use radium_text::splice::{lemma_moved_boundary, lemma_splice_valid, moved};

use super::Buffer;
use radium_text::rope::{EditError, byte_length};
use radium_text::span::Span;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

pub open spec fn moved_mark(mark: Option<int>, start: int, end: int, inserted: int) -> Option<int> {
    match mark {
        Some(offset) => Some(moved(offset, start, end, inserted)),
        None => None,
    }
}

fn shift(
    offset: usize,
    start: usize,
    end: usize,
    inserted: usize,
    Ghost(length): Ghost<int>,
) -> (result: usize)
    requires
        start <= end <= length,
        offset <= length,
        length - (end - start) + inserted <= usize::MAX,
    ensures
        result == moved(offset as int, start as int, end as int, inserted as int),
{
    if offset <= start {
        offset
    } else if offset < end {
        start
    } else {
        offset - (end - start) + inserted
    }
}

impl Buffer {
    #[allow(clippy::manual_map, reason = "a match keeps the Verus proof simple")]
    pub(super) fn replace(&mut self, start: usize, end: usize, text: &str) -> (result: Result<(), EditError>)
        requires
            start <= end <= old(self).spec_text().len(),
            is_char_boundary(old(self).spec_text(), start as int),
            is_char_boundary(old(self).spec_text(), end as int),
        ensures
            match result {
                Ok(()) => {
                    &&& final(self).spec_text() == spliced(
                        old(self).spec_text(),
                        start as int,
                        end as int,
                        text.spec_bytes(),
                    )
                    &&& final(self).spec_point() == moved(
                        old(self).spec_point(),
                        start as int,
                        end as int,
                        text.spec_bytes().len() as int,
                    )
                    &&& final(self).spec_mark() == moved_mark(
                        old(self).spec_mark(),
                        start as int,
                        end as int,
                        text.spec_bytes().len() as int,
                    )
                },
                Err(_) => *final(self) == *old(self) && old(self).spec_text().len() - (end - start)
                    + text.spec_bytes().len() > usize::MAX,
            },
    {
        let previous = self.take();
        proof {
            use_type_invariant(&previous);
            previous.lemma_placed();
        }
        let ghost before = previous.spec_text();
        let ghost length = previous.spec_text().len() as int;
        let inserted = byte_length(text);
        let span = Span::new(start, end).unwrap_or(Span::empty(start));
        let name = previous.name;
        let mut document = previous.document;
        let point = previous.point;
        let mark = previous.mark;
        let goal = previous.goal;
        let active = previous.active;
        if let Err(error) = document.edit(span, text) {
            *self = Buffer { name, document, point, mark, goal, active };
            return Err(error);
        }
        proof {
            document.lemma_valid();
            assert(valid_utf8(encode_utf8(text@)));
            lemma_moved_boundary(before, start as int, end as int, text.spec_bytes(), point as int);
            if let Some(mark) = mark {
                lemma_moved_boundary(before, start as int, end as int, text.spec_bytes(), mark as int);
            }
        }
        let mark = match mark {
            Some(mark) => Some(shift(mark, start, end, inserted, Ghost(length))),
            None => None,
        };
        let point = shift(point, start, end, inserted, Ghost(length));
        *self = Buffer { name, document, point, mark, goal: None, active: false };
        Ok(())
    }

    pub(super) fn delete(&mut self, start: usize, end: usize)
        requires
            start <= end <= old(self).spec_text().len(),
            is_char_boundary(old(self).spec_text(), start as int),
            is_char_boundary(old(self).spec_text(), end as int),
        ensures
            final(self).spec_text() == old(self).spec_text().take(start as int) + old(
                self,
            ).spec_text().skip(end as int),
            final(self).spec_point() == moved(old(self).spec_point(), start as int, end as int, 0),
            final(self).spec_mark() == moved_mark(old(self).spec_mark(), start as int, end as int, 0),
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let empty = String::new();
        let nothing = empty.as_str();
        proof {
            assert(nothing.spec_bytes() =~= Seq::<u8>::empty());
            assert(old(self).spec_text().take(start as int) + nothing.spec_bytes() + old(
                self,
            ).spec_text().skip(end as int) =~= old(self).spec_text().take(start as int) + old(
                self,
            ).spec_text().skip(end as int));
        }
        let _ = self.replace(start, end, nothing);
    }

    pub fn change(&mut self, start: usize, end: usize, text: &str) -> (result: bool)
        ensures
            result ==> final(self).spec_text() == spliced(
                old(self).spec_text(),
                start as int,
                end as int,
                text.spec_bytes(),
            ),
            !result ==> final(self).spec_text() == old(self).spec_text(),
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let rope = self.document.rope();
        if start > end || end > rope.len() || !rope.is_char_boundary(start) || !rope.is_char_boundary(end) {
            return false;
        }
        self.replace(start, end, text).is_ok()
    }

    pub fn insert(&mut self, text: &str) -> (result: Result<(), EditError>)
        ensures
            match result {
                Ok(()) => {
                    &&& final(self).spec_text() == spliced(
                        old(self).spec_text(),
                        old(self).spec_point(),
                        old(self).spec_point(),
                        text.spec_bytes(),
                    )
                    &&& final(self).spec_point() == old(self).spec_point()
                        + text.spec_bytes().len()
                    &&& final(self).spec_mark() == moved_mark(
                        old(self).spec_mark(),
                        old(self).spec_point(),
                        old(self).spec_point(),
                        text.spec_bytes().len() as int,
                    )
                },
                Err(_) => *final(self) == *old(self),
            },
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let point = self.point;
        let ghost before = self.spec_text();
        self.replace(point, point, text)?;
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
            assert(valid_utf8(encode_utf8(text@)));
            lemma_splice_valid(before, point as int, point as int, text.spec_bytes());
        }
        self.point = point + byte_length(text);
        Ok(())
    }

    pub fn delete_char(&mut self) -> (result: bool)
        ensures
            result ==> final(self).spec_text().len() < old(self).spec_text().len()
                && final(self).spec_point() == old(self).spec_point(),
            !result ==> *final(self) == *old(self),
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let point = self.point;
        let Some(next) = self.document.rope().next_boundary(point) else {
            return false;
        };
        self.delete(point, next);
        true
    }

    pub fn delete_backward_char(&mut self) -> (result: bool)
        ensures
            result ==> final(self).spec_text().len() < old(self).spec_text().len()
                && final(self).spec_point() < old(self).spec_point(),
            !result ==> *final(self) == *old(self),
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let point = self.point;
        if point == 0 {
            return false;
        }
        let previous = self.document.rope().floor_boundary(point - 1);
        self.delete(previous, point);
        true
    }
}

}
