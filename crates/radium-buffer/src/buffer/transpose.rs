use vstd::prelude::*;

use super::Buffer;
use radium_text::rope::Rope;
use radium_text::span::Span;

#[cfg(test)]
mod tests;

verus! {

fn piece(rope: &Rope, start: usize, end: usize) -> (result: Option<String>) {
    let span = Span::new(start, end)?;
    rope.slice(span).ok()
}

impl Buffer {
    pub fn transpose_chars(&mut self) -> (result: bool)
        ensures
            !result ==> final(self).spec_text() == old(self).spec_text(),
    {
        let rope = self.document.rope();
        let point = self.point;
        let at_end = match rope.byte_at(point) {
            Some(byte) => byte == b'\n',
            None => true,
        };
        if point == 0 {
            return false;
        }
        let middle = if at_end {
            rope.floor_boundary(point - 1)
        } else {
            point
        };
        if middle == 0 {
            return false;
        }
        let start = rope.floor_boundary(middle - 1);
        let end = if at_end {
            point
        } else {
            match rope.next_boundary(middle) {
                Some(next) => next,
                None => return false,
            }
        };
        let Some(first) = piece(rope, start, middle) else {
            return false;
        };
        let Some(mut swapped) = piece(rope, middle, end) else {
            return false;
        };
        swapped.push_str(first.as_str());
        let changed = self.change(start, end, swapped.as_str());
        if changed {
            let _moved = self.goto(end);
        }
        changed
    }
}

}
