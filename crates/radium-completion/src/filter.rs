use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;

#[cfg(verus_only)]
use crate::pattern::matches_all;

use crate::pattern::Pattern;

#[cfg(test)]
mod tests;

verus! {

pub open spec fn matching(pattern: Pattern, candidates: Seq<&str>, count: int) -> Seq<usize>
    decreases count,
{
    if count <= 0 {
        Seq::empty()
    } else if matches_all(pattern.spec_parts(), candidates[count - 1].spec_bytes()) {
        matching(pattern, candidates, count - 1).push((count - 1) as usize)
    } else {
        matching(pattern, candidates, count - 1)
    }
}

#[must_use]
pub fn filter(pattern: &Pattern, candidates: &[&str]) -> (result: Vec<usize>)
    ensures
        result@ == matching(*pattern, candidates@, candidates@.len() as int),
{
    let mut result: Vec<usize> = Vec::new();
    let mut index = 0;
    while index < candidates.len()
        invariant
            index <= candidates@.len(),
            result@ == matching(*pattern, candidates@, index as int),
        decreases candidates@.len() - index,
    {
        if pattern.matches(candidates[index]) {
            result.push(index);
        }
        index += 1;
    }
    result
}

}
