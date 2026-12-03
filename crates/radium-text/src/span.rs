use vstd::prelude::*;

#[cfg(test)]
mod tests;

verus! {

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Span {
    start: usize,
    end: usize,
}

impl Span {
    #[verifier::type_invariant]
    spec fn ordered(self) -> bool {
        self.start <= self.end
    }

    pub closed spec fn spec_start(self) -> int {
        self.start as int
    }

    pub closed spec fn spec_end(self) -> int {
        self.end as int
    }

    pub open spec fn spec_len(self) -> int {
        self.spec_end() - self.spec_start()
    }

    #[must_use]
    pub fn new(start: usize, end: usize) -> (result: Option<Span>)
        ensures
            match result {
                Some(span) => span.spec_start() == start && span.spec_end() == end,
                None => start > end,
            },
    {
        if start <= end {
            Some(Span { start, end })
        } else {
            None
        }
    }

    #[must_use]
    pub fn empty(at: usize) -> (result: Span)
        ensures
            result.spec_start() == at,
            result.spec_end() == at,
    {
        Span { start: at, end: at }
    }

    #[must_use]
    pub fn start(&self) -> (result: usize)
        ensures
            result == self.spec_start(),
            result <= self.spec_end(),
    {
        proof {
            use_type_invariant(self);
        }
        self.start
    }

    #[must_use]
    pub fn end(&self) -> (result: usize)
        ensures
            result == self.spec_end(),
            self.spec_start() <= result,
    {
        proof {
            use_type_invariant(self);
        }
        self.end
    }

    #[must_use]
    pub fn len(&self) -> (result: usize)
        ensures
            result == self.spec_end() - self.spec_start(),
    {
        proof {
            use_type_invariant(self);
        }
        self.end - self.start
    }

    #[must_use]
    pub fn is_empty(&self) -> (result: bool)
        ensures
            result == (self.spec_start() == self.spec_end()),
    {
        self.start == self.end
    }

    #[must_use]
    pub fn contains(&self, offset: usize) -> (result: bool)
        ensures
            result == (self.spec_start() <= offset < self.spec_end()),
    {
        self.start <= offset && offset < self.end
    }
}

}
