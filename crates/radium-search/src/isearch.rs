use vstd::prelude::*;

use crate::matching::insensitive;
use crate::search::{find_backward, find_forward};

#[cfg(verus_only)]
use crate::matching::{lowercase, occurs_at};

#[cfg(test)]
mod tests;

verus! {

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Step {
    pub length: usize,
    pub point: usize,
    pub other: usize,
    pub forward: bool,
    pub found: bool,
    pub wrapped: bool,
}

pub open spec fn begin(step: Step) -> int {
    if step.forward { step.other as int } else { step.point as int }
}

pub open spec fn end(step: Step) -> int {
    if step.forward { step.point as int } else { step.other as int }
}

pub open spec fn shows(step: Step, string: Seq<u8>, text: Seq<u8>) -> bool {
    step.found ==> {
        &&& step.length == string.len()
        &&& end(step) == begin(step) + string.len()
        &&& occurs_at(text, string, lowercase(string), begin(step))
    }
}

pub struct Isearch {
    start: usize,
    string: Vec<u8>,
    top: Step,
    earlier: Vec<Step>,
}

impl Isearch {
    pub closed spec fn spec_string(&self) -> Seq<u8> {
        self.string@
    }

    pub closed spec fn spec_top(&self) -> Step {
        self.top
    }

    pub closed spec fn spec_earlier(&self) -> Seq<Step> {
        self.earlier@
    }

    #[must_use]
    pub fn new(start: usize, forward: bool) -> (result: Isearch)
        ensures
            result.spec_string().len() == 0,
            result.spec_top().point == start,
            result.spec_top().found,
    {
        let top = Step { length: 0, point: start, other: start, forward, found: true, wrapped: false };
        Isearch { start, string: Vec::new(), top, earlier: Vec::new() }
    }

    #[must_use]
    pub fn start(&self) -> usize {
        self.start
    }

    #[must_use]
    pub fn string(&self) -> (result: &[u8])
        ensures
            result@ == self.spec_string(),
    {
        self.string.as_slice()
    }

    #[must_use]
    pub fn step(&self) -> (result: Step)
        ensures
            result == self.spec_top(),
    {
        self.top
    }

    #[must_use]
    pub fn span(&self) -> Option<(usize, usize)> {
        if !self.top.found || self.top.length == 0 {
            return None;
        }
        if self.top.forward {
            Some((self.top.other, self.top.point))
        } else {
            Some((self.top.point, self.top.other))
        }
    }

    fn failed(&self, forward: bool, wrapped: bool) -> (result: Step)
        ensures
            !result.found,
    {
        Step {
            length: self.string.len(),
            point: self.top.point,
            other: self.top.other,
            forward,
            found: false,
            wrapped,
        }
    }

    fn forward_step(&self, text: &[u8], from: usize, wrapped: bool) -> (result: Step)
        ensures
            shows(result, self.spec_string(), text@),
    {
        let string = self.string.as_slice();
        match find_forward(text, string, insensitive(string), from) {
            Some(at) => Step {
                length: string.len(),
                point: at + string.len(),
                other: at,
                forward: true,
                found: true,
                wrapped,
            },
            None => self.failed(true, wrapped),
        }
    }

    fn backward_step(&self, text: &[u8], limit: usize, wrapped: bool) -> (result: Step)
        ensures
            shows(result, self.spec_string(), text@),
    {
        let string = self.string.as_slice();
        match find_backward(text, string, insensitive(string), limit) {
            Some(at) => Step {
                length: string.len(),
                point: at,
                other: at + string.len(),
                forward: false,
                found: true,
                wrapped,
            },
            None => self.failed(false, wrapped),
        }
    }

    fn advance(&mut self, next: Step)
        ensures
            final(self).spec_top() == next,
            final(self).spec_string() == old(self).spec_string(),
    {
        self.earlier.push(self.top);
        self.top = next;
    }

    pub fn add(&mut self, text: &[u8], bytes: &[u8])
        ensures
            shows(final(self).spec_top(), final(self).spec_string(), text@),
    {
        let mut index = 0;
        while index < bytes.len()
            invariant
                index <= bytes@.len(),
            decreases bytes@.len() - index,
        {
            self.string.push(bytes[index]);
            index += 1;
        }
        let top = self.top;
        let next = if top.forward {
            self.forward_step(text, top.other, top.wrapped)
        } else {
            self.backward_step(text, top.point.saturating_add(self.string.len()), top.wrapped)
        };
        self.advance(next);
    }

    pub fn repeat(&mut self, text: &[u8], forward: bool)
        ensures
            final(self).spec_top() == old(self).spec_top() || final(self).spec_string().len() == 0 || shows(
                final(self).spec_top(),
                final(self).spec_string(),
                text@,
            ),
    {
        let top = self.top;
        let length = self.string.len();
        let wrap = forward == top.forward && !top.found;
        if length == 0 {
            if forward != top.forward {
                let turned = Step { forward, ..top };
                self.advance(turned);
            }
            return;
        }
        let wrapped = top.wrapped || wrap;
        let next = if forward {
            self.forward_step(text, if wrap { 0 } else { top.point }, wrapped)
        } else {
            let limit = if wrap { text.len() } else { top.point.saturating_add(length) - 1 };
            self.backward_step(text, limit, wrapped)
        };
        self.advance(next);
    }

    pub fn back(&mut self) -> (result: bool)
        ensures
            result == (old(self).spec_earlier().len() > 0),
            result ==> final(self).spec_earlier().len() == old(self).spec_earlier().len() - 1,
    {
        match self.earlier.pop() {
            Some(step) => {
                self.top = step;
                self.string.truncate(step.length);
                true
            },
            None => false,
        }
    }

    pub fn recover(&mut self) {
        while !self.top.found && !self.earlier.is_empty()
            decreases self.earlier@.len(),
        {
            let _popped = self.back();
        }
    }
}

}
