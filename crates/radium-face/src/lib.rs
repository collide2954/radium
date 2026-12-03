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

}
