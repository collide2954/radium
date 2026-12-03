use vstd::prelude::*;

#[cfg(test)]
mod tests;

verus! {

pub const KILL_RING_LIMIT: usize = 120;

pub struct KillRing {
    kills: Vec<String>,
    limit: usize,
    pointer: usize,
}

impl Default for KillRing {
    fn default() -> Self {
        KillRing::new()
    }
}

impl KillRing {
    #[verifier::type_invariant]
    spec fn well_formed(self) -> bool {
        &&& 1 <= self.limit
        &&& self.kills@.len() <= self.limit
        &&& self.kills@.len() == 0 ==> self.pointer == 0
        &&& self.kills@.len() > 0 ==> self.pointer < self.kills@.len()
    }

    pub closed spec fn spec_len(&self) -> nat {
        self.kills@.len()
    }

    pub closed spec fn spec_limit(&self) -> nat {
        self.limit as nat
    }

    pub closed spec fn spec_pointer(&self) -> nat {
        self.pointer as nat
    }

    pub closed spec fn spec_newest(&self) -> Option<Seq<char>> {
        if self.kills@.len() == 0 {
            None
        } else {
            Some(self.kills@.last()@)
        }
    }

    pub closed spec fn spec_current(&self) -> Option<Seq<char>> {
        if self.kills@.len() == 0 {
            None
        } else {
            Some(self.kills@[self.pointer as int]@)
        }
    }

    #[must_use]
    pub fn new() -> (result: KillRing)
        ensures
            result.spec_len() == 0,
            result.spec_limit() == KILL_RING_LIMIT,
    {
        KillRing::with_limit(KILL_RING_LIMIT)
    }

    #[must_use]
    pub fn with_limit(limit: usize) -> (result: KillRing)
        ensures
            result.spec_len() == 0,
            result.spec_limit() == if limit == 0 {
                1
            } else {
                limit
            },
    {
        let limit = if limit == 0 {
            1
        } else {
            limit
        };
        KillRing { kills: Vec::new(), limit, pointer: 0 }
    }

    fn at_newest(kills: Vec<String>, limit: usize) -> (result: KillRing)
        requires
            1 <= limit,
            kills@.len() <= limit,
        ensures
            result.spec_len() == kills@.len(),
            result.spec_limit() == limit,
            result.spec_current() == result.spec_newest(),
            kills@.len() > 0 ==> result.spec_newest() == Some(kills@.last()@),
    {
        let pointer = if kills.is_empty() {
            0
        } else {
            kills.len() - 1
        };
        KillRing { kills, limit, pointer }
    }

    fn take(&mut self) -> (result: KillRing)
        ensures
            result == *old(self),
    {
        let mut previous = KillRing::with_limit(1);
        core::mem::swap(self, &mut previous);
        previous
    }

    #[must_use]
    pub fn len(&self) -> (result: usize)
        ensures
            result == self.spec_len(),
    {
        self.kills.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> (result: bool)
        ensures
            result == (self.spec_len() == 0),
    {
        self.kills.is_empty()
    }

    #[must_use]
    pub fn current(&self) -> (result: Option<&str>)
        ensures
            match result {
                Some(text) => self.spec_current() == Some(text@),
                None => self.spec_current() == None::<Seq<char>>,
            },
    {
        proof {
            use_type_invariant(self);
        }
        if self.kills.is_empty() {
            None
        } else {
            Some(self.kills[self.pointer].as_str())
        }
    }

    pub fn kill(&mut self, text: String)
        ensures
            text@.len() == 0 ==> *final(self) == *old(self),
            text@.len() > 0 ==> final(self).spec_current() == Some(text@),
            text@.len() > 0 ==> final(self).spec_newest() == Some(text@),
            final(self).spec_limit() == old(self).spec_limit(),
    {
        if text.is_empty() {
            return;
        }
        let previous = self.take();
        proof {
            use_type_invariant(&previous);
        }
        let limit = previous.limit;
        let mut kills = previous.kills;
        kills.push(text);
        if kills.len() > limit {
            kills.remove(0);
        }
        *self = KillRing::at_newest(kills, limit);
    }

    pub fn append(&mut self, text: &str)
        ensures
            text@.len() == 0 ==> *final(self) == *old(self),
            text@.len() > 0 ==> final(self).spec_current() == Some(
                match old(self).spec_newest() {
                    Some(newest) => newest + text@,
                    None => text@,
                },
            ),
    {
        if text.is_empty() {
            return;
        }
        let previous = self.take();
        proof {
            use_type_invariant(&previous);
        }
        let limit = previous.limit;
        let mut kills = previous.kills;
        let joined = match kills.pop() {
            Some(mut newest) => {
                newest.push_str(text);
                newest
            },
            None => text.to_owned(),
        };
        kills.push(joined);
        *self = KillRing::at_newest(kills, limit);
    }

    pub fn prepend(&mut self, text: &str)
        ensures
            text@.len() == 0 ==> *final(self) == *old(self),
            text@.len() > 0 ==> final(self).spec_current() == Some(
                match old(self).spec_newest() {
                    Some(newest) => text@ + newest,
                    None => text@,
                },
            ),
    {
        if text.is_empty() {
            return;
        }
        let previous = self.take();
        proof {
            use_type_invariant(&previous);
        }
        let limit = previous.limit;
        let mut kills = previous.kills;
        let mut joined = text.to_owned();
        if let Some(newest) = kills.pop() {
            joined.push_str(newest.as_str());
        }
        kills.push(joined);
        *self = KillRing::at_newest(kills, limit);
    }

    pub fn rotate(&mut self, count: usize) -> (result: Option<&str>)
        ensures
            final(self).spec_len() == old(self).spec_len(),
            old(self).spec_len() > 0 ==> final(self).spec_pointer() as int == (old(
                self,
            ).spec_pointer() + old(self).spec_len() - (count as int) % (old(self).spec_len() as int))
                % (old(self).spec_len() as int),
            match result {
                Some(text) => final(self).spec_current() == Some(text@),
                None => final(self).spec_len() == 0,
            },
    {
        proof {
            use_type_invariant(&*self);
        }
        let length = self.kills.len();
        if length == 0 {
            return None;
        }
        let step = count % length;
        proof {
            let pointer = self.pointer as int;
            let size = length as int;
            let moved = step as int;
            if pointer >= moved {
                assert((pointer + size - moved) % size == pointer - moved) by (nonlinear_arith)
                    requires
                        0 <= pointer - moved < size,
                ;
            } else {
                assert((pointer + size - moved) % size == pointer + size - moved)
                    by (nonlinear_arith)
                    requires
                        0 <= pointer + size - moved < size,
                ;
            }
        }
        self.pointer = if self.pointer >= step {
            self.pointer - step
        } else {
            length - (step - self.pointer)
        };
        self.current()
    }
}

}
