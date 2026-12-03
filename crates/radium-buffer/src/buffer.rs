use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;
#[cfg(verus_only)]
use vstd::utf8::{is_char_boundary, valid_utf8};

use radium_text::document::Document;

mod editing;
mod killing;
mod marking;
mod motion;
mod paragraphs;
mod spacing;
mod transpose;
mod words;

#[cfg(test)]
mod tests;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

pub open spec fn placed(text: Seq<u8>, offset: int) -> bool {
    0 <= offset <= text.len() && is_char_boundary(text, offset)
}

pub open spec fn mark_placed(text: Seq<u8>, mark: Option<int>) -> bool {
    match mark {
        Some(offset) => placed(text, offset),
        None => true,
    }
}

pub struct Buffer {
    name: String,
    document: Document,
    point: usize,
    mark: Option<usize>,
    goal: Option<usize>,
    active: bool,
}

pub open spec fn as_int(offset: Option<usize>) -> Option<int> {
    match offset {
        Some(at) => Some(at as int),
        None => None,
    }
}

impl Buffer {
    #[verifier::type_invariant]
    spec fn well_formed(self) -> bool {
        &&& placed(self.document.spec_text(), self.point as int)
        &&& mark_placed(self.document.spec_text(), as_int(self.mark))
    }

    pub closed spec fn spec_document(&self) -> Document {
        self.document
    }

    pub closed spec fn spec_text(&self) -> Seq<u8> {
        self.document.spec_text()
    }

    pub closed spec fn spec_point(&self) -> int {
        self.point as int
    }

    pub closed spec fn spec_mark(&self) -> Option<int> {
        as_int(self.mark)
    }

    pub closed spec fn spec_active(&self) -> bool {
        self.active
    }

    pub proof fn lemma_placed(tracked &self)
        ensures
            valid_utf8(self.spec_text()),
            self.spec_text().len() <= usize::MAX,
            placed(self.spec_text(), self.spec_point()),
            mark_placed(self.spec_text(), self.spec_mark()),
    {
        use_type_invariant(self);
        self.document.lemma_valid();
    }

    #[must_use]
    pub fn new(name: &str, text: &str) -> (result: Buffer)
        ensures
            result.spec_text() == text.spec_bytes(),
            result.spec_point() == 0,
            result.spec_mark() == None::<int>,
    {
        let document = Document::new(text);
        proof {
            document.lemma_valid();
        }
        Buffer { name: name.to_owned(), document, point: 0, mark: None, goal: None, active: false }
    }

    fn take(&mut self) -> (result: Buffer)
        ensures
            result == *old(self),
    {
        let mut previous = Buffer::new("", "");
        core::mem::swap(self, &mut previous);
        previous
    }

    pub fn join_undo(&mut self) -> (result: bool)
        ensures
            final(self).spec_text() == old(self).spec_text(),
            final(self).spec_point() == old(self).spec_point(),
            final(self).spec_mark() == old(self).spec_mark(),
            final(self).spec_active() == old(self).spec_active(),
    {
        let previous = self.take();
        proof {
            use_type_invariant(&previous);
        }
        let mut document = previous.document;
        let joined = document.join_last();
        *self = Buffer {
            name: previous.name,
            document,
            point: previous.point,
            mark: previous.mark,
            goal: previous.goal,
            active: previous.active,
        };
        joined
    }

    pub fn undo(&mut self) -> (result: bool)
        ensures
            match old(self).spec_document().spec_undo_text() {
                Some(text) => result && final(self).spec_text() == text,
                None => !result && final(self).spec_text() == old(self).spec_text()
                    && final(self).spec_point() == old(self).spec_point()
                    && final(self).spec_mark() == old(self).spec_mark(),
            },
    {
        let previous = self.take();
        proof {
            use_type_invariant(&previous);
            previous.lemma_placed();
        }
        let mut document = previous.document;
        let changed = document.undo();
        *self = Buffer::placed_in(previous.name, document, previous.point, previous.mark);
        changed
    }

    pub fn redo(&mut self) -> (result: bool)
        ensures
            match old(self).spec_document().spec_redo_text() {
                Some(text) => result && final(self).spec_text() == text,
                None => !result && final(self).spec_text() == old(self).spec_text()
                    && final(self).spec_point() == old(self).spec_point()
                    && final(self).spec_mark() == old(self).spec_mark(),
            },
    {
        let previous = self.take();
        proof {
            use_type_invariant(&previous);
            previous.lemma_placed();
        }
        let mut document = previous.document;
        let changed = document.redo();
        *self = Buffer::placed_in(previous.name, document, previous.point, previous.mark);
        changed
    }

    #[allow(clippy::manual_map, reason = "a match keeps the Verus proof simple")]
    fn placed_in(name: String, document: Document, point: usize, mark: Option<usize>) -> (result:
        Buffer)
        ensures
            result.spec_text() == document.spec_text(),
            placed(document.spec_text(), point as int) ==> result.spec_point() == point,
            mark_placed(document.spec_text(), as_int(mark)) ==> result.spec_mark() == as_int(mark),
    {
        proof {
            document.lemma_valid();
        }
        let rope = document.rope();
        let point = rope.floor_boundary(point);
        let mark = match mark {
            Some(mark) => Some(rope.floor_boundary(mark)),
            None => None,
        };
        Buffer { name, document, point, mark, goal: None, active: false }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        self.name.as_str()
    }

    #[allow(clippy::assigning_clones, reason = "Verus has no specification for clone_into")]
    pub fn rename(&mut self, name: &str)
        ensures
            final(self).spec_text() == old(self).spec_text(),
            final(self).spec_point() == old(self).spec_point(),
            final(self).spec_mark() == old(self).spec_mark(),
    {
        proof {
            use_type_invariant(&*self);
        }
        self.name = name.to_owned();
    }

    #[must_use]
    pub fn document(&self) -> (result: &Document)
        ensures
            result.spec_text() == self.spec_text(),
    {
        &self.document
    }

    #[must_use]
    pub fn point(&self) -> (result: usize)
        ensures
            result == self.spec_point(),
    {
        self.point
    }

    #[must_use]
    pub fn mark(&self) -> (result: Option<usize>)
        ensures
            as_int(result) == self.spec_mark(),
    {
        self.mark
    }
}

}
