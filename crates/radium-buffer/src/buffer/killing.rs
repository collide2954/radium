use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::utf8::{encode_utf8, is_char_boundary};

use super::Buffer;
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
}

}
