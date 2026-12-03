use vstd::prelude::*;

#[cfg(verus_only)]
use crate::token::Token;
#[cfg(verus_only)]
use crate::tree::{lemma_push, tokens_of};

use crate::token::TokenKind;
use crate::tree::{Entry, NodeKind, SyntaxTree};

#[cfg(test)]
mod tests;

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
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Run {
    pub face: Face,
    pub length: usize,
}

pub open spec fn runs_match(runs: Seq<Run>, tokens: Seq<Token>) -> bool {
    &&& runs.len() == tokens.len()
    &&& forall|index: int| 0 <= index < runs.len() ==> #[trigger] runs[index].length == tokens[index].length
}

fn face_of(kind: TokenKind) -> Face {
    match kind {
        TokenKind::Whitespace | TokenKind::LineFeed | TokenKind::Name | TokenKind::QuotedName
        | TokenKind::Placeholder => Face::Default,
        TokenKind::Comment => Face::Comment,
        TokenKind::Number => Face::Number,
        TokenKind::String => Face::String,
        TokenKind::If | TokenKind::Else | TokenKind::Repeat | TokenKind::While
        | TokenKind::Function | TokenKind::For | TokenKind::In | TokenKind::Next
        | TokenKind::Break | TokenKind::Lambda => Face::Keyword,
        TokenKind::True | TokenKind::False | TokenKind::Null | TokenKind::Inf | TokenKind::NaN
        | TokenKind::Na => Face::Constant,
        TokenKind::Comma | TokenKind::Semicolon | TokenKind::LeftParen | TokenKind::RightParen
        | TokenKind::LeftBrace | TokenKind::RightBrace | TokenKind::LeftBracket
        | TokenKind::LeftDoubleBracket | TokenKind::RightBracket => Face::Delimiter,
        TokenKind::UnclosedString | TokenKind::UnclosedQuotedName | TokenKind::UnclosedSpecial
        | TokenKind::Unknown => Face::Error,
        _ => Face::Operator,
    }
}

fn face_in(kind: TokenKind, parent: Option<NodeKind>) -> Face {
    match (kind, parent) {
        (TokenKind::Name | TokenKind::QuotedName, Some(NodeKind::Call)) => Face::Function,
        (TokenKind::Name, Some(NodeKind::Parameter)) => Face::Parameter,
        _ => face_of(kind),
    }
}

#[must_use]
pub fn highlight(tree: &SyntaxTree) -> (runs: Vec<Run>)
    ensures
        runs_match(runs@, tokens_of(tree.spec_entries())),
{
    let entries = tree.entries();
    let mut runs: Vec<Run> = Vec::with_capacity(entries.len());
    let mut parent: Option<NodeKind> = None;
    let mut index = 0;
    while index < entries.len()
        invariant
            index <= entries@.len(),
            entries@ == tree.spec_entries(),
            runs_match(runs@, tokens_of(entries@.take(index as int))),
        decreases entries@.len() - index,
    {
        proof {
            assert(entries@.take(index + 1) =~= entries@.take(index as int).push(
                entries@[index as int],
            ));
            lemma_push(entries@.take(index as int), entries@[index as int]);
        }
        match entries[index] {
            Entry::Open(kind) => {
                parent = Some(kind);
            },
            Entry::Token(token) => {
                runs.push(Run { face: face_in(token.kind, parent), length: token.length });
                parent = None;
            },
            Entry::Close => {
                parent = None;
            },
        }
        index += 1;
    }
    proof {
        assert(entries@.take(entries@.len() as int) =~= entries@);
    }
    runs
}

}
