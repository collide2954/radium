use vstd::prelude::*;

use super::Buffer;

#[cfg(test)]
mod tests;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

pub open spec fn is_blank(byte: u8) -> bool {
    byte == 32u8 || byte == 9u8
}

#[must_use]
pub fn blank_byte(byte: u8) -> (result: bool)
    ensures
        result == is_blank(byte),
{
    byte == b' ' || byte == b'\t'
}

impl Buffer {
    fn blanks_after(&self, from: usize) -> (result: usize)
        requires
            from <= self.spec_text().len(),
        ensures
            from <= result <= self.spec_text().len(),
    {
        proof {
            use_type_invariant(self);
            self.lemma_placed();
        }
        let rope = self.document.rope();
        let mut end = from;
        loop
            invariant
                from <= end <= self.spec_text().len() <= usize::MAX,
                rope.spec_bytes() == self.spec_text(),
            decreases self.spec_text().len() - end,
        {
            match rope.byte_at(end) {
                Some(byte) if blank_byte(byte) => end += 1,
                _ => return end,
            }
        }
    }

    fn blanks_before(&self, from: usize) -> (result: usize)
        ensures
            result <= from,
    {
        let rope = self.document.rope();
        let mut start = from;
        loop
            invariant
                start <= from,
            decreases start,
        {
            if start == 0 {
                return 0;
            }
            match rope.byte_at(start - 1) {
                Some(byte) if blank_byte(byte) => start -= 1,
                _ => return start,
            }
        }
    }

    pub fn back_to_indentation(&mut self)
        ensures
            final(self).kept(old(self)),
    {
        self.beginning_of_line();
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let end = self.blanks_after(self.point);
        let _moved = self.goto(end);
    }

    pub fn delete_horizontal_space(&mut self) -> (result: bool)
        ensures
            !result ==> final(self).spec_text() == old(self).spec_text(),
    {
        let start = self.blanks_before(self.point);
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let end = self.blanks_after(self.point);
        let changed = start < end && self.change(start, end, "");
        if changed {
            let _moved = self.goto(start);
        }
        changed
    }

    pub fn just_one_space(&mut self) -> (result: bool)
        ensures
            !result ==> final(self).spec_text() == old(self).spec_text(),
    {
        let start = self.blanks_before(self.point);
        proof {
            use_type_invariant(&*self);
            self.lemma_placed();
        }
        let end = self.blanks_after(self.point);
        if end - start == 1 && self.document.rope().byte_at(start) == Some(b' ') {
            return self.goto(end);
        }
        let changed = self.change(start, end, " ");
        if changed {
            let _moved = self.goto(start) && self.forward_char();
        }
        changed
    }

    pub fn open_line(&mut self) -> (result: bool)
        ensures
            !result ==> *final(self) == *old(self),
    {
        let point = self.point;
        let inserted = self.insert("\n").is_ok();
        if inserted {
            let _moved = self.goto(point);
        }
        inserted
    }
}

}
