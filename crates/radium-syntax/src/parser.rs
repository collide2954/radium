use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;
#[cfg(verus_only)]
use vstd::utf8::is_char_boundary;

#[cfg(verus_only)]
use crate::lexer::covered;
#[cfg(verus_only)]
use crate::tree::{depth, lemma_concat, lemma_push, tokens_of};

use crate::lexer::lex;
use crate::token::{Token, TokenKind};
use crate::tree::{Entry, NodeKind, SyntaxTree};

mod blocks;
mod expression;
mod lists;

#[cfg(test)]
mod tests;

verus! {

pub open spec fn starts(kind: TokenKind) -> bool {
    match kind {
        TokenKind::Name | TokenKind::QuotedName | TokenKind::Number | TokenKind::String
        | TokenKind::Placeholder | TokenKind::True | TokenKind::False | TokenKind::Null
        | TokenKind::Inf | TokenKind::NaN | TokenKind::Na | TokenKind::Next | TokenKind::Break
        | TokenKind::UnclosedString | TokenKind::UnclosedQuotedName | TokenKind::If
        | TokenKind::Repeat | TokenKind::While | TokenKind::Function | TokenKind::For
        | TokenKind::Lambda | TokenKind::LeftParen | TokenKind::LeftBrace | TokenKind::Minus
        | TokenKind::Plus | TokenKind::Bang | TokenKind::Tilde | TokenKind::Question => true,
        _ => false,
    }
}

fn starts_expression(kind: TokenKind) -> (result: bool)
    ensures
        result == starts(kind),
{
    matches!(
        kind,
        TokenKind::Name | TokenKind::QuotedName | TokenKind::Number | TokenKind::String
            | TokenKind::Placeholder | TokenKind::True | TokenKind::False | TokenKind::Null
            | TokenKind::Inf | TokenKind::NaN | TokenKind::Na | TokenKind::Next
            | TokenKind::Break | TokenKind::UnclosedString | TokenKind::UnclosedQuotedName
            | TokenKind::If | TokenKind::Repeat | TokenKind::While | TokenKind::Function
            | TokenKind::For | TokenKind::Lambda | TokenKind::LeftParen | TokenKind::LeftBrace
            | TokenKind::Minus | TokenKind::Plus | TokenKind::Bang | TokenKind::Tilde
            | TokenKind::Question
    )
}

fn is_trivia(kind: TokenKind, lines: bool) -> bool {
    match kind {
        TokenKind::Whitespace | TokenKind::Comment => true,
        TokenKind::LineFeed => !lines,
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
    &&& before.entries@.len() <= after.entries@.len()
    &&& depth(after.entries@) == depth(before.entries@) + change
}

spec fn rest(parser: Parser) -> int {
    parser.tokens@.len() - parser.pos
}

spec fn starts_at(parser: Parser) -> bool {
    parser.pos < parser.tokens@.len() && starts(parser.tokens@[parser.pos as int].kind)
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

    fn at_expression(&self) -> (result: bool)
        ensures
            result == starts_at(*self),
    {
        match self.kind() {
            Some(kind) => starts_expression(kind),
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

    fn wrap(&mut self, mark: usize, kinds: &[NodeKind])
        requires
            well(*old(self)),
            mark <= old(self).entries@.len(),
        ensures
            kept(*final(self), *old(self), kinds@.len() as int),
            final(self).pos == old(self).pos,
    {
        if kinds.is_empty() {
            return;
        }
        let ghost before = self.entries@;
        let mut tail = self.entries.split_off(mark);
        let ghost head = self.entries@;
        proof {
            assert(before =~= head + tail@);
            lemma_concat(head, tail@);
        }
        let mut index = kinds.len();
        while index > 0
            invariant
                index <= kinds@.len(),
                self.entries@.len() == head.len() + kinds@.len() - index,
                tokens_of(self.entries@) == tokens_of(head),
                depth(self.entries@) == depth(head) + kinds@.len() - index,
            decreases index,
        {
            index -= 1;
            proof {
                lemma_push(self.entries@, Entry::Open(kinds@[index as int]));
            }
            self.entries.push(Entry::Open(kinds[index]));
        }
        proof {
            lemma_concat(self.entries@, tail@);
        }
        self.entries.append(&mut tail);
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

    fn too_deep(&mut self)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
            starts_at(*old(self)) ==> old(self).pos < final(self).pos,
    {
        if self.pos < self.tokens.len() {
            self.error_token();
        } else {
            self.open(NodeKind::Error);
            self.close();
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

    fn next_significant(&self, from: usize) -> Option<TokenKind> {
        let mut index = from;
        while index < self.tokens.len() && is_trivia(self.tokens[index].kind, false)
            decreases self.tokens@.len() - index,
        {
            index += 1;
        }
        if index < self.tokens.len() {
            Some(self.tokens[index].kind)
        } else {
            None
        }
    }

    fn file(&mut self)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
            final(self).pos == final(self).tokens@.len(),
    {
        let ghost start = *self;
        self.open(NodeKind::File);
        while self.pos < self.tokens.len()
            invariant
                kept(*self, start, 1),
            decreases rest(*self),
        {
            self.skip_trivia(false);
            if let Some(kind) = self.kind() {
                if starts_expression(kind) {
                    self.expression(0, true);
                } else {
                    self.error_or_separator(kind);
                }
            }
        }
        self.close();
    }

    fn error_or_separator(&mut self, kind: TokenKind)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            final(self).pos == old(self).pos + 1,
    {
        if matches!(kind, TokenKind::Semicolon) {
            self.bump();
        } else {
            self.error_token();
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
    parser.file();
    proof {
        assert(tokens@.take(tokens@.len() as int) =~= tokens@);
    }
    SyntaxTree::new(parser.entries)
}

}
