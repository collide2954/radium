use vstd::prelude::*;

#[cfg(verus_only)]
use super::{kept, rest, starts, well};

use super::{Parser, starts_expression};
use crate::token::TokenKind;
use crate::tree::NodeKind;

verus! {

impl Parser<'_> {
    pub(super) fn body(&mut self, lines: bool)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
        decreases rest(*old(self)), 6nat,
    {
        self.skip_trivia(false);
        if self.at_expression() {
            self.expression(0, lines);
        }
    }

    fn condition(&mut self)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
        decreases rest(*old(self)), 6nat,
    {
        self.skip_trivia(false);
        if self.expect(TokenKind::LeftParen) {
            self.body(false);
            self.skip_trivia(false);
            self.expect(TokenKind::RightParen);
        }
    }

    pub(super) fn paren(&mut self)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
        decreases rest(*old(self)), 1nat,
    {
        self.open(NodeKind::Paren);
        self.bump();
        self.body(false);
        self.skip_trivia(false);
        self.expect(TokenKind::RightParen);
        self.close();
    }

    pub(super) fn brace(&mut self)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
        decreases rest(*old(self)), 1nat,
    {
        let ghost start = *self;
        self.open(NodeKind::Brace);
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
            if matches!(kind, TokenKind::RightBrace) {
                break;
            }
            if starts_expression(kind) {
                self.expression(0, true);
            } else {
                self.error_or_separator(kind);
            }
        }
        self.expect(TokenKind::RightBrace);
        self.close();
    }

    pub(super) fn function(&mut self, lines: bool)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
        decreases rest(*old(self)), 1nat,
    {
        self.open(NodeKind::Function);
        self.bump();
        self.skip_trivia(false);
        if self.is(TokenKind::LeftParen) {
            self.parameters();
        }
        self.body(lines);
        self.close();
    }

    pub(super) fn if_else(&mut self, lines: bool)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
        decreases rest(*old(self)), 1nat,
    {
        self.open(NodeKind::If);
        self.bump();
        self.condition();
        self.body(lines);
        if matches!(self.next_significant(self.pos), Some(TokenKind::Else)) {
            self.skip_trivia(false);
            self.expect(TokenKind::Else);
            self.body(lines);
        }
        self.close();
    }

    pub(super) fn for_loop(&mut self, lines: bool)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
        decreases rest(*old(self)), 1nat,
    {
        self.open(NodeKind::For);
        self.bump();
        self.skip_trivia(false);
        if self.expect(TokenKind::LeftParen) {
            self.skip_trivia(false);
            self.expect(TokenKind::Name);
            self.skip_trivia(false);
            self.expect(TokenKind::In);
            self.body(false);
            self.skip_trivia(false);
            self.expect(TokenKind::RightParen);
        }
        self.body(lines);
        self.close();
    }

    pub(super) fn while_loop(&mut self, lines: bool)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
        decreases rest(*old(self)), 1nat,
    {
        self.open(NodeKind::While);
        self.bump();
        self.condition();
        self.body(lines);
        self.close();
    }

    pub(super) fn repeat_loop(&mut self, lines: bool)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
        decreases rest(*old(self)), 1nat,
    {
        self.open(NodeKind::Repeat);
        self.bump();
        self.body(lines);
        self.close();
    }
}

}
