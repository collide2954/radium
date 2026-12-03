use vstd::prelude::*;

#[cfg(verus_only)]
use super::{kept, rest, starts, starts_at, well};

use super::{MAX_NESTING, Parser};
use crate::token::TokenKind;
use crate::tree::NodeKind;

verus! {

fn binary_power(kind: TokenKind) -> Option<(u8, u8)> {
    match kind {
        TokenKind::Question => Some((2, 3)),
        TokenKind::Equal => Some((5, 4)),
        TokenKind::LeftAssign | TokenKind::SuperAssign | TokenKind::ColonEqual => Some((7, 6)),
        TokenKind::RightAssign | TokenKind::RightSuperAssign => Some((8, 9)),
        TokenKind::Tilde => Some((10, 11)),
        TokenKind::Or | TokenKind::OrOr => Some((12, 13)),
        TokenKind::And | TokenKind::AndAnd => Some((14, 15)),
        TokenKind::EqualEqual | TokenKind::NotEqual | TokenKind::Less | TokenKind::Greater
        | TokenKind::LessEqual | TokenKind::GreaterEqual => Some((18, 19)),
        TokenKind::Plus | TokenKind::Minus => Some((20, 21)),
        TokenKind::Star | TokenKind::Slash => Some((22, 23)),
        TokenKind::Special | TokenKind::Pipe | TokenKind::PipeBind => Some((24, 25)),
        TokenKind::Colon => Some((26, 27)),
        TokenKind::Power => Some((31, 30)),
        _ => None,
    }
}

fn unary_power(kind: TokenKind) -> u8 {
    match kind {
        TokenKind::Minus | TokenKind::Plus => 28,
        TokenKind::Bang => 16,
        TokenKind::Tilde => 10,
        _ => 2,
    }
}

impl Parser<'_> {
    pub(super) fn expression(&mut self, power: u8, lines: bool)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
            starts_at(*old(self)) ==> old(self).pos < final(self).pos,
        decreases rest(*old(self)), 5nat,
    {
        let ghost start = *self;
        if self.nesting >= MAX_NESTING {
            self.too_deep();
            return;
        }
        let saved = self.nesting;
        self.nesting = saved + 1;
        let mark = self.entries.len();
        self.prefix(lines);
        let mut wraps: Vec<NodeKind> = Vec::new();
        loop
            invariant
                start == *old(self),
                kept(*self, start, -wraps@.len()),
                mark <= self.entries@.len(),
                starts_at(start) ==> start.pos < self.pos,
            decreases rest(*self),
        {
            self.skip_trivia(lines);
            let Some(kind) = self.kind() else {
                break;
            };
            let Some((left, right)) = binary_power(kind) else {
                break;
            };
            if left < power {
                break;
            }
            self.bump();
            self.skip_trivia(false);
            self.expression(right, lines);
            self.close();
            wraps.push(NodeKind::Binary);
        }
        self.wrap(mark, wraps.as_slice());
        self.nesting = saved;
    }

    fn prefix(&mut self, lines: bool)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
            starts_at(*old(self)) ==> old(self).pos < final(self).pos,
        decreases rest(*old(self)), 4nat,
    {
        let ghost start = *self;
        let mark = self.entries.len();
        self.primary(lines);
        let mut wraps: Vec<NodeKind> = Vec::new();
        loop
            invariant
                start == *old(self),
                kept(*self, start, -wraps@.len()),
                mark <= self.entries@.len(),
                starts_at(start) ==> start.pos < self.pos,
            decreases rest(*self),
        {
            self.skip_trivia(lines);
            let Some(kind) = self.kind() else {
                break;
            };
            let (node, closer) = match kind {
                TokenKind::LeftParen => (NodeKind::Call, TokenKind::RightParen),
                TokenKind::LeftBracket => (NodeKind::Index, TokenKind::RightBracket),
                TokenKind::LeftDoubleBracket => (NodeKind::DoubleIndex, TokenKind::RightBracket),
                TokenKind::Dollar | TokenKind::At => (NodeKind::Extract, kind),
                TokenKind::ColonColon | TokenKind::ColonColonColon => (NodeKind::Namespace, kind),
                _ => break,
            };
            if matches!(node, NodeKind::Extract | NodeKind::Namespace) {
                self.member();
            } else {
                self.arguments(closer, matches!(node, NodeKind::DoubleIndex));
            }
            self.close();
            wraps.push(node);
        }
        self.wrap(mark, wraps.as_slice());
    }

    fn member(&mut self)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
    {
        self.bump();
        self.skip_trivia(false);
        if matches!(
            self.kind(),
            Some(TokenKind::Name | TokenKind::QuotedName | TokenKind::String)
        ) {
            self.bump();
        }
    }

    fn primary(&mut self, lines: bool)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
            starts_at(*old(self)) ==> old(self).pos < final(self).pos,
        decreases rest(*old(self)), 3nat,
    {
        let Some(kind) = self.kind() else {
            self.open(NodeKind::Error);
            self.close();
            return;
        };
        match kind {
            TokenKind::Name | TokenKind::QuotedName | TokenKind::Number | TokenKind::String
            | TokenKind::Placeholder | TokenKind::True | TokenKind::False | TokenKind::Null
            | TokenKind::Inf | TokenKind::NaN | TokenKind::Na | TokenKind::Next
            | TokenKind::Break | TokenKind::UnclosedString | TokenKind::UnclosedQuotedName => {
                self.bump();
            },
            TokenKind::Minus | TokenKind::Plus | TokenKind::Bang | TokenKind::Tilde
            | TokenKind::Question => {
                self.open(NodeKind::Unary);
                self.bump();
                self.skip_trivia(false);
                self.expression(unary_power(kind), lines);
                self.close();
            },
            TokenKind::LeftParen => self.paren(),
            TokenKind::LeftBrace => self.brace(),
            TokenKind::Function | TokenKind::Lambda => self.function(lines),
            TokenKind::If => self.if_else(lines),
            TokenKind::For => self.for_loop(lines),
            TokenKind::While => self.while_loop(lines),
            TokenKind::Repeat => self.repeat_loop(lines),
            _ => {
                self.open(NodeKind::Error);
                self.close();
            },
        }
    }
}

}
