use vstd::prelude::*;

verus! {

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    Default,
    Keyword,
    Constant,
    Number,
    String,
    Comment,
    Operator,
    Delimiter,
    Function,
    Parameter,
    Key,
    Heading,
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Run {
    pub face: Face,
    pub length: usize,
}

pub open spec fn total(runs: Seq<Run>) -> int
    decreases runs.len(),
{
    if runs.len() == 0 {
        0
    } else {
        total(runs.drop_last()) + runs.last().length
    }
}

pub proof fn lemma_total_append(first: Seq<Run>, second: Seq<Run>)
    ensures
        total(first + second) == total(first) + total(second),
    decreases second.len(),
{
    if second.len() == 0 {
        assert(first + second =~= first);
    } else {
        lemma_total_append(first, second.drop_last());
        assert((first + second).drop_last() =~= first + second.drop_last());
    }
}

}
