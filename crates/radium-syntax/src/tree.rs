use vstd::prelude::*;

use crate::token::Token;

verus! {

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeKind {
    File,
    Error,
    Paren,
    Brace,
    Unary,
    Binary,
    Call,
    Index,
    DoubleIndex,
    Extract,
    Namespace,
    Arguments,
    Argument,
    Function,
    Parameters,
    Parameter,
    If,
    For,
    While,
    Repeat,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Entry {
    Open(NodeKind),
    Token(Token),
    Close,
}

pub open spec fn tokens_of(entries: Seq<Entry>) -> Seq<Token>
    decreases entries.len(),
{
    if entries.len() == 0 {
        Seq::empty()
    } else {
        let rest = tokens_of(entries.drop_last());
        match entries.last() {
            Entry::Token(token) => rest.push(token),
            _ => rest,
        }
    }
}

pub open spec fn depth(entries: Seq<Entry>) -> int
    decreases entries.len(),
{
    if entries.len() == 0 {
        0
    } else {
        depth(entries.drop_last()) + match entries.last() {
            Entry::Open(_) => 1int,
            Entry::Close => -1int,
            Entry::Token(_) => 0int,
        }
    }
}

pub proof fn lemma_push(entries: Seq<Entry>, entry: Entry)
    ensures
        tokens_of(entries.push(entry)) == match entry {
            Entry::Token(token) => tokens_of(entries).push(token),
            _ => tokens_of(entries),
        },
        depth(entries.push(entry)) == depth(entries) + match entry {
            Entry::Open(_) => 1int,
            Entry::Close => -1int,
            Entry::Token(_) => 0int,
        },
{
    assert(entries.push(entry).drop_last() =~= entries);
}

pub proof fn lemma_concat(left: Seq<Entry>, right: Seq<Entry>)
    ensures
        tokens_of(left + right) == tokens_of(left) + tokens_of(right),
        depth(left + right) == depth(left) + depth(right),
    decreases right.len(),
{
    if right.len() == 0 {
        assert(left + right =~= left);
        assert(tokens_of(left) + tokens_of(right) =~= tokens_of(left));
    } else {
        assert((left + right).drop_last() =~= left + right.drop_last());
        lemma_concat(left, right.drop_last());
        if let Entry::Token(token) = right.last() {
            assert(tokens_of(left) + tokens_of(right.drop_last()).push(token) =~= (tokens_of(left)
                + tokens_of(right.drop_last())).push(token));
        }
    }
}

pub proof fn lemma_insert_open(entries: Seq<Entry>, at: int, kind: NodeKind)
    requires
        0 <= at <= entries.len(),
    ensures
        tokens_of(entries.insert(at, Entry::Open(kind))) == tokens_of(entries),
        depth(entries.insert(at, Entry::Open(kind))) == depth(entries) + 1,
{
    let head = entries.take(at);
    let tail = entries.skip(at);
    let opened = head.push(Entry::Open(kind));
    assert(entries =~= head + tail);
    assert(entries.insert(at, Entry::Open(kind)) =~= opened + tail);
    lemma_push(head, Entry::Open(kind));
    lemma_concat(head, tail);
    lemma_concat(opened, tail);
}

pub struct SyntaxTree {
    entries: Vec<Entry>,
}

impl SyntaxTree {
    pub closed spec fn spec_entries(&self) -> Seq<Entry> {
        self.entries@
    }

    pub(crate) fn new(entries: Vec<Entry>) -> (result: SyntaxTree)
        ensures
            result.spec_entries() == entries@,
    {
        SyntaxTree { entries }
    }

    #[must_use]
    pub fn entries(&self) -> (result: &[Entry])
        ensures
            result@ == self.spec_entries(),
    {
        self.entries.as_slice()
    }
}

}
