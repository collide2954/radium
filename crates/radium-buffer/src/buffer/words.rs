use vstd::prelude::*;

use super::Buffer;

verus! {

pub open spec fn is_word(byte: u8) -> bool {
    (b'0' <= byte <= b'9') || (b'A' <= byte <= b'Z') || (b'a' <= byte <= b'z') || byte >= 128
}

#[allow(clippy::manual_is_ascii_check, reason = "vstd specifies the ASCII checks only for char")]
#[must_use]
pub fn word_byte(byte: u8) -> (result: bool)
    ensures
        result == is_word(byte),
{
    matches!(byte, b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z' | 128..=255)
}

impl Buffer {
    pub(super) fn word_end(&self) -> (result: usize)
        ensures
            self.spec_point() <= result <= self.spec_text().len(),
    {
        proof {
            use_type_invariant(self);
            self.lemma_placed();
        }
        let rope = self.document.rope();
        let mut end = self.point;
        let mut inside = false;
        loop
            invariant
                self.spec_point() <= end <= self.spec_text().len() <= usize::MAX,
                rope.spec_bytes() == self.spec_text(),
            decreases self.spec_text().len() - end,
        {
            let Some(byte) = rope.byte_at(end) else {
                return end;
            };
            let word = word_byte(byte);
            if inside && !word {
                return end;
            }
            inside = word;
            end += 1;
        }
    }

    pub(super) fn word_start(&self) -> (result: usize)
        ensures
            result <= self.spec_point(),
    {
        let rope = self.document.rope();
        let mut start = self.point;
        let mut inside = false;
        loop
            invariant
                start <= self.spec_point(),
            decreases start,
        {
            if start == 0 {
                return 0;
            }
            let Some(byte) = rope.byte_at(start - 1) else {
                return start;
            };
            let word = word_byte(byte);
            if inside && !word {
                return start;
            }
            inside = word;
            start -= 1;
        }
    }

    pub fn forward_word(&mut self) -> (result: bool)
        ensures
            final(self).kept(old(self)),
            result ==> old(self).spec_point() < final(self).spec_point(),
            !result ==> final(self).spec_point() == old(self).spec_point(),
    {
        let end = self.word_end();
        end > self.point && self.goto(end)
    }

    pub fn backward_word(&mut self) -> (result: bool)
        ensures
            final(self).kept(old(self)),
            result ==> final(self).spec_point() < old(self).spec_point(),
            !result ==> final(self).spec_point() == old(self).spec_point(),
    {
        let start = self.word_start();
        start < self.point && self.goto(start)
    }
}

}
