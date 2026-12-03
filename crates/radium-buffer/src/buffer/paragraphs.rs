use vstd::prelude::*;

use super::Buffer;

#[cfg(test)]
mod tests;

verus! {

impl Buffer {
    fn blank_line(&self, line: usize) -> (result: bool) {
        let rope = self.document.rope();
        let Some(start) = rope.line_start(line) else {
            return true;
        };
        let Some(end) = rope.line_end(line) else {
            return true;
        };
        let mut at = start;
        while at < end
            decreases end - at,
        {
            match rope.byte_at(at) {
                Some(byte) if byte == b' ' || byte == b'\t' => at += 1,
                _ => return false,
            }
        }
        true
    }

    pub fn forward_paragraph(&mut self)
        ensures
            final(self).kept(old(self)),
    {
        let rope = self.document.rope();
        let last = rope.last_line();
        let Some(mut line) = rope.line_of(self.point) else {
            return;
        };
        while line < last && self.blank_line(line)
            decreases last - line,
        {
            line += 1;
        }
        while line < last && !self.blank_line(line)
            decreases last - line,
        {
            line += 1;
        }
        let target = if self.blank_line(line) {
            rope.line_start(line).unwrap_or(rope.len())
        } else {
            rope.len()
        };
        let _moved = self.goto(target);
    }

    pub fn backward_paragraph(&mut self)
        ensures
            final(self).kept(old(self)),
    {
        let rope = self.document.rope();
        let Some(mut line) = rope.line_of(self.point) else {
            return;
        };
        while line > 0 && self.blank_line(line)
            decreases line,
        {
            line -= 1;
        }
        while line > 0 && !self.blank_line(line)
            decreases line,
        {
            line -= 1;
        }
        let target = if self.blank_line(line) {
            rope.line_start(line).unwrap_or(0)
        } else {
            0
        };
        let _moved = self.goto(target);
    }
}

}
