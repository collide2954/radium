use vstd::prelude::*;

#[cfg(verus_only)]
use super::{kept, rest, starts, starts_at, well};

use super::{Parser, starts_expression};
use crate::token::TokenKind;
use crate::tree::NodeKind;

verus! {

impl Parser<'_> {
    fn named(&self) -> (result: bool)
        requires
            self.tokens@.len() <= usize::MAX,
        ensures
            result ==> self.pos < self.tokens@.len(),
    {
        matches!(
            self.kind(),
            Some(TokenKind::Name | TokenKind::QuotedName | TokenKind::String | TokenKind::Null)
        ) && matches!(self.next_significant(self.pos + 1), Some(TokenKind::Equal))
    }

    fn argument(&mut self)
        requires
            well(*old(self)),
            starts_at(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
        decreases rest(*old(self)), 6nat,
    {
        self.open(NodeKind::Argument);
        if self.named() {
            self.bump();
            self.skip_trivia(false);
            self.expect(TokenKind::Equal);
            self.body(false);
        } else {
            self.expression(0, false);
        }
        self.close();
    }

    pub(super) fn arguments(&mut self, closer: TokenKind, double: bool)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
        decreases rest(*old(self)), 2nat,
    {
        let ghost start = *self;
        self.open(NodeKind::Arguments);
        self.bump();
        loop
            invariant
                start == *old(self),
                kept(*self, start, 1),
                start.pos < self.pos,
            decreases rest(*self),
        {
            self.skip_trivia(false);
            let Some(kind) = self.kind() else {
                break;
            };
            if kind == closer || matches!(kind, TokenKind::RightBrace) {
                break;
            }
            if matches!(kind, TokenKind::Comma) {
                self.bump();
            } else if starts_expression(kind) {
                self.argument();
            } else {
                self.error_token();
            }
        }
        if self.expect(closer) && double {
            self.expect(closer);
        }
        self.close();
    }

    fn parameter(&mut self)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
        decreases rest(*old(self)), 6nat,
    {
        self.open(NodeKind::Parameter);
        self.bump();
        self.skip_trivia(false);
        if self.expect(TokenKind::Equal) {
            self.body(false);
        }
        self.close();
    }

    pub(super) fn parameters(&mut self)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
        decreases rest(*old(self)), 2nat,
    {
        let ghost start = *self;
        self.open(NodeKind::Parameters);
        self.bump();
        loop
            invariant
                start == *old(self),
                kept(*self, start, 1),
                start.pos < self.pos,
            decreases rest(*self),
        {
            self.skip_trivia(false);
            let Some(kind) = self.kind() else {
                break;
            };
            match kind {
                TokenKind::RightParen | TokenKind::RightBrace => break,
                TokenKind::Comma => self.bump(),
                TokenKind::Name => self.parameter(),
                _ => self.error_token(),
            }
        }
        self.expect(TokenKind::RightParen);
        self.close();
    }
}

}
