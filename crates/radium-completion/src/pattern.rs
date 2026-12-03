use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;

#[cfg(test)]
mod tests;

mod search;

#[cfg(verus_only)]
pub use self::search::{fold, occurs, occurs_at, same};

verus! {

pub open spec fn is_upper(byte: u8) -> bool {
    b'A' <= byte <= b'Z'
}

pub open spec fn lowercase(bytes: Seq<u8>) -> bool {
    forall|index: int| 0 <= index < bytes.len() ==> !is_upper(#[trigger] bytes[index])
}

pub open spec fn well_formed(part: Component) -> bool {
    &&& part.bytes@.len() > 0
    &&& forall|index: int| 0 <= index < part.bytes@.len() ==> #[trigger] part.bytes@[index] != b' '
    &&& part.insensitive == lowercase(part.bytes@)
}

pub open spec fn matches_all(parts: Seq<Component>, text: Seq<u8>) -> bool {
    forall|index: int| 0 <= index < parts.len() ==> occurs(text, #[trigger] parts[index].bytes@, parts[index].insensitive)
}

pub struct Component {
    pub bytes: Vec<u8>,
    pub insensitive: bool,
}

pub struct Pattern {
    parts: Vec<Component>,
}

impl Pattern {
    pub closed spec fn spec_parts(&self) -> Seq<Component> {
        self.parts@
    }

    #[must_use]
    pub fn new(input: &str) -> (pattern: Pattern)
        ensures
            forall|index: int| 0 <= index < pattern.spec_parts().len() ==> well_formed(#[trigger] pattern.spec_parts()[index]),
    {
        let bytes = input.as_bytes();
        let mut parts: Vec<Component> = Vec::new();
        let mut index = 0;
        while index < bytes.len()
            invariant
                index <= bytes@.len(),
                forall|at: int| 0 <= at < parts@.len() ==> well_formed(#[trigger] parts@[at]),
            decreases bytes@.len() - index,
        {
            if bytes[index] == b' ' {
                index += 1;
            } else {
                let (part, end) = Self::component(bytes, index);
                parts.push(part);
                index = end;
            }
        }
        Pattern { parts }
    }

    fn component(bytes: &[u8], start: usize) -> (result: (Component, usize))
        requires
            start < bytes@.len(),
            bytes@[start as int] != b' ',
        ensures
            well_formed(result.0),
            start < result.1 <= bytes@.len(),
    {
        let mut part: Vec<u8> = Vec::new();
        let mut lower = true;
        let mut index = start;
        while index < bytes.len() && bytes[index] != b' '
            invariant
                start <= index <= bytes@.len(),
                part@.len() == index - start,
                index == start ==> bytes@[start as int] != b' ',
                forall|at: int| 0 <= at < part@.len() ==> #[trigger] part@[at] != b' ',
                lower == lowercase(part@),
            decreases bytes@.len() - index,
        {
            let byte = bytes[index];
            proof {
                assert(lowercase(part@.push(byte)) == (lowercase(part@) && !is_upper(byte))) by {
                    if !lowercase(part@) {
                        let witness = choose|at: int| 0 <= at < part@.len() && is_upper(#[trigger] part@[at]);
                        assert(part@.push(byte)[witness] == part@[witness]);
                    }
                    if is_upper(byte) {
                        assert(part@.push(byte)[part@.len() as int] == byte);
                    }
                    if lowercase(part@) && !is_upper(byte) {
                        assert forall|at: int| 0 <= at < part@.len() + 1 implies !is_upper(
                            #[trigger] part@.push(byte)[at],
                        ) by {
                            if at < part@.len() {
                                assert(part@.push(byte)[at] == part@[at]);
                            }
                        }
                    }
                }
            }
            lower = lower && !search::is_upper_byte(byte);
            part.push(byte);
            index += 1;
        }
        (Component { bytes: part, insensitive: lower }, index)
    }

    #[must_use]
    pub fn components(&self) -> (result: &[Component])
        ensures
            result@ == self.spec_parts(),
    {
        self.parts.as_slice()
    }

    #[must_use]
    pub fn matches(&self, candidate: &str) -> (result: bool)
        ensures
            result == matches_all(self.spec_parts(), candidate.spec_bytes()),
    {
        let text = candidate.as_bytes();
        let mut index = 0;
        while index < self.parts.len()
            invariant
                index <= self.parts@.len(),
                text@ == candidate.spec_bytes(),
                matches_all(self.parts@.take(index as int), text@),
            decreases self.parts@.len() - index,
        {
            let part = &self.parts[index];
            if !search::find(text, part.bytes.as_slice(), part.insensitive) {
                return false;
            }
            proof {
                assert forall|at: int| 0 <= at < index + 1 implies occurs(
                    text@,
                    #[trigger] self.parts@.take(index + 1)[at].bytes@,
                    self.parts@.take(index + 1)[at].insensitive,
                ) by {
                    if at < index {
                        assert(self.parts@.take(index + 1)[at] == self.parts@.take(index as int)[at]);
                    }
                }
            }
            index += 1;
        }
        proof {
            assert(self.parts@.take(self.parts@.len() as int) =~= self.parts@);
        }
        true
    }
}

}
