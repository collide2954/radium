use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;
#[cfg(verus_only)]
use vstd::utf8::is_char_boundary;

#[cfg(verus_only)]
use crate::lexer::covered;
#[cfg(verus_only)]
use crate::tree::{depth, lemma_push, tokens_of};

use crate::lexer::lex;
use crate::token::{Token, TokenKind};
use crate::tree::{Entry, NodeKind, SyntaxTree};

mod tables;
mod values;

#[cfg(test)]
mod tests;

verus! {

pub open spec fn starts_key(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::Bare | TokenKind::BasicString | TokenKind::LiteralString)
}

pub open spec fn starts_value(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Bare | TokenKind::Plus | TokenKind::BasicString | TokenKind::LiteralString
            | TokenKind::MultilineBasicString | TokenKind::MultilineLiteralString
            | TokenKind::UnclosedString | TokenKind::LeftBracket | TokenKind::LeftBrace
    )
}

fn is_key_start(kind: TokenKind) -> (result: bool)
    ensures
        result == starts_key(kind),
{
    matches!(kind, TokenKind::Bare | TokenKind::BasicString | TokenKind::LiteralString)
}

fn is_value_start(kind: TokenKind) -> (result: bool)
    ensures
        result == starts_value(kind),
{
    matches!(
        kind,
        TokenKind::Bare | TokenKind::Plus | TokenKind::BasicString | TokenKind::LiteralString
            | TokenKind::MultilineBasicString | TokenKind::MultilineLiteralString
            | TokenKind::UnclosedString | TokenKind::LeftBracket | TokenKind::LeftBrace
    )
}

fn is_trivia(kind: TokenKind, lines: bool) -> bool {
    match kind {
        TokenKind::Whitespace | TokenKind::Comment => true,
        TokenKind::LineFeed => lines,
        _ => false,
    }
}

const MAX_NESTING: usize = 256;

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    entries: Vec<Entry>,
    nesting: usize,
}

spec fn well(parser: Parser) -> bool {
    &&& parser.pos <= parser.tokens@.len() <= usize::MAX
    &&& tokens_of(parser.entries@) == parser.tokens@.take(parser.pos as int)
}

spec fn kept(after: Parser, before: Parser, change: int) -> bool {
    &&& well(after)
    &&& after.tokens == before.tokens
    &&& before.pos <= after.pos
    &&& depth(after.entries@) == depth(before.entries@) + change
}

spec fn rest(parser: Parser) -> int {
    parser.tokens@.len() - parser.pos
}

spec fn at_key(parser: Parser) -> bool {
    parser.pos < parser.tokens@.len() && starts_key(parser.tokens@[parser.pos as int].kind)
}

spec fn at_value(parser: Parser) -> bool {
    parser.pos < parser.tokens@.len() && starts_value(parser.tokens@[parser.pos as int].kind)
}

impl Parser<'_> {
    fn kind(&self) -> (result: Option<TokenKind>)
        ensures
            match result {
                Some(kind) => self.pos < self.tokens@.len() && kind
                    == self.tokens@[self.pos as int].kind,
                None => self.pos >= self.tokens@.len(),
            },
    {
        if self.pos < self.tokens.len() {
            Some(self.tokens[self.pos].kind)
        } else {
            None
        }
    }

    fn kind_at(&self, index: usize) -> Option<TokenKind> {
        if index < self.tokens.len() {
            Some(self.tokens[index].kind)
        } else {
            None
        }
    }

    fn is(&self, kind: TokenKind) -> (result: bool)
        ensures
            result ==> self.pos < self.tokens@.len(),
    {
        match self.kind() {
            Some(found) => found == kind,
            None => false,
        }
    }

    fn bump(&mut self)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            final(self).pos == old(self).pos + 1,
    {
        let token = self.tokens[self.pos];
        proof {
            lemma_push(self.entries@, Entry::Token(token));
            assert(self.tokens@.take(self.pos + 1) =~= self.tokens@.take(self.pos as int).push(
                token,
            ));
        }
        self.entries.push(Entry::Token(token));
        self.pos += 1;
    }

    fn open(&mut self, kind: NodeKind)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), 1),
            final(self).pos == old(self).pos,
    {
        proof {
            lemma_push(self.entries@, Entry::Open(kind));
        }
        self.entries.push(Entry::Open(kind));
    }

    fn close(&mut self)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), -1),
            final(self).pos == old(self).pos,
    {
        proof {
            lemma_push(self.entries@, Entry::Close);
        }
        self.entries.push(Entry::Close);
    }

    fn expect(&mut self, kind: TokenKind) -> (result: bool)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
            result ==> old(self).pos < final(self).pos,
    {
        if self.is(kind) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn error_token(&mut self)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            final(self).pos == old(self).pos + 1,
    {
        self.open(NodeKind::Error);
        self.bump();
        self.close();
    }

    fn empty_error(&mut self)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
            final(self).pos == old(self).pos,
    {
        self.open(NodeKind::Error);
        self.close();
    }

    fn skip_trivia(&mut self, lines: bool)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
    {
        let ghost start = *self;
        while self.pos < self.tokens.len() && is_trivia(self.tokens[self.pos].kind, lines)
            invariant
                kept(*self, start, 0),
            decreases rest(*self),
        {
            self.bump();
        }
    }
}

#[must_use]
pub fn parse(text: &str) -> (tree: SyntaxTree)
    ensures
        covered(tokens_of(tree.spec_entries())) == text.spec_bytes().len(),
        forall|index: int|
            0 <= index < tokens_of(tree.spec_entries()).len() ==> #[trigger] tokens_of(
                tree.spec_entries(),
            )[index].length > 0,
        forall|count: int|
            0 <= count <= tokens_of(tree.spec_entries()).len() ==> is_char_boundary(
                text.spec_bytes(),
                #[trigger] covered(tokens_of(tree.spec_entries()).take(count)),
            ),
        depth(tree.spec_entries()) == 0,
{
    let tokens = lex(text);
    let count = tokens.len();
    let mut parser = Parser {
        tokens: tokens.as_slice(),
        pos: 0,
        entries: Vec::with_capacity(count),
        nesting: 0,
    };
    proof {
        assert(tokens@.take(0) =~= tokens_of(Seq::<Entry>::empty()));
    }
    parser.document();
    proof {
        assert(tokens@.take(tokens@.len() as int) =~= tokens@);
    }
    SyntaxTree::new(parser.entries)
}

}
