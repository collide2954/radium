use vstd::prelude::*;

#[cfg(verus_only)]
use crate::token::Token;
#[cfg(verus_only)]
use crate::tree::{lemma_push, tokens_of};

use radium_face::{Face, Run};

use crate::token::TokenKind;
use crate::tree::{Entry, NodeKind, SyntaxTree};

#[cfg(test)]
mod tests;

verus! {

pub open spec fn runs_match(runs: Seq<Run>, tokens: Seq<Token>) -> bool {
    &&& runs.len() == tokens.len()
    &&& forall|index: int| 0 <= index < runs.len() ==> #[trigger] runs[index].length == tokens[index].length
}

fn is_string(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::BasicString | TokenKind::LiteralString | TokenKind::MultilineBasicString
            | TokenKind::MultilineLiteralString
    )
}

fn scalar_face(kind: TokenKind, first: u8) -> Face {
    if is_string(kind) {
        Face::String
    } else if matches!(kind, TokenKind::Bare) && (first == b't' || first == b'f') {
        Face::Constant
    } else {
        Face::Number
    }
}

fn plain_face(kind: TokenKind) -> Face {
    match kind {
        TokenKind::Equal => Face::Operator,
        TokenKind::Dot | TokenKind::Comma | TokenKind::LeftBracket | TokenKind::RightBracket
        | TokenKind::LeftBrace | TokenKind::RightBrace => Face::Delimiter,
        _ => Face::Error,
    }
}

fn face_in(kind: TokenKind, current: Option<NodeKind>, heading: bool, first: u8) -> Face {
    match (kind, current) {
        (TokenKind::Comment, _) => Face::Comment,
        (TokenKind::Whitespace | TokenKind::LineFeed, _) => Face::Default,
        (TokenKind::UnclosedString | TokenKind::Unknown, _) | (_, Some(NodeKind::Error)) => {
            Face::Error
        },
        (TokenKind::Dot, Some(NodeKind::Key)) => Face::Delimiter,
        (_, Some(NodeKind::Key)) => if heading {
            Face::Heading
        } else {
            Face::Key
        },
        (_, Some(NodeKind::Scalar)) => scalar_face(kind, first),
        _ => plain_face(kind),
    }
}

fn first_byte(bytes: &[u8], offset: usize) -> u8 {
    if offset < bytes.len() {
        bytes[offset]
    } else {
        0
    }
}

fn after(offset: usize, length: usize) -> usize {
    if length <= usize::MAX - offset {
        offset + length
    } else {
        usize::MAX
    }
}

#[must_use]
pub fn highlight(tree: &SyntaxTree, text: &str) -> (runs: Vec<Run>)
    ensures
        runs_match(runs@, tokens_of(tree.spec_entries())),
{
    let entries = tree.entries();
    let bytes = text.as_bytes();
    let mut runs: Vec<Run> = Vec::with_capacity(entries.len());
    let mut current: Option<NodeKind> = None;
    let mut heading = false;
    let mut offset: usize = 0;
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
                if matches!(kind, NodeKind::Key) {
                    heading = matches!(current, Some(NodeKind::Table | NodeKind::ArrayTable));
                }
                current = Some(kind);
            },
            Entry::Token(token) => {
                let first = first_byte(bytes, offset);
                runs.push(
                    Run { face: face_in(token.kind, current, heading, first), length: token.length },
                );
                offset = after(offset, token.length);
            },
            Entry::Close => {
                current = None;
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
