use vstd::prelude::*;

#[cfg(verus_only)]
use super::{at_key, at_value, kept, rest, starts_key, starts_value, well};

use super::{MAX_NESTING, Parser, is_key_start, is_value_start};
use crate::token::TokenKind;
use crate::tree::NodeKind;

verus! {

fn joins_scalar(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::Bare | TokenKind::Plus | TokenKind::Dot | TokenKind::Colon)
}

impl Parser<'_> {
    fn spaced_time(&self) -> bool
        requires
            self.pos <= self.tokens@.len(),
    {
        if self.tokens.len() - self.pos < 3 {
            return false;
        }
        let space = self.tokens[self.pos];
        matches!(space.kind, TokenKind::Whitespace) && space.length == 1 && matches!(
            self.tokens[self.pos + 1].kind,
            TokenKind::Bare
        ) && matches!(self.tokens[self.pos + 2].kind, TokenKind::Colon)
    }

    fn scalar(&mut self)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
    {
        let ghost start = *self;
        self.open(NodeKind::Scalar);
        let joined = matches!(self.tokens[self.pos].kind, TokenKind::Bare | TokenKind::Plus);
        self.bump();
        while joined && self.pos < self.tokens.len() && (joins_scalar(self.tokens[self.pos].kind)
            || self.spaced_time())
            invariant
                kept(*self, start, 1),
                start.pos < self.pos,
            decreases rest(*self),
        {
            self.bump();
        }
        self.close();
    }

    pub(super) fn value(&mut self)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
            at_value(*old(self)) ==> old(self).pos < final(self).pos,
        decreases rest(*old(self)), 3nat,
    {
        let Some(kind) = self.kind() else {
            self.empty_error();
            return;
        };
        if !is_value_start(kind) {
            self.empty_error();
            return;
        }
        if self.nesting >= MAX_NESTING {
            self.error_token();
            return;
        }
        let saved = self.nesting;
        self.nesting = saved + 1;
        match kind {
            TokenKind::LeftBracket => self.array(),
            TokenKind::LeftBrace => self.inline_table(),
            _ => self.scalar(),
        }
        self.nesting = saved;
    }

    fn array(&mut self)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
        decreases rest(*old(self)), 2nat,
    {
        let ghost start = *self;
        self.open(NodeKind::Array);
        self.bump();
        loop
            invariant
                start == *old(self),
                kept(*self, start, 1),
                start.pos < self.pos,
            decreases rest(*self),
        {
            self.skip_trivia(true);
            let Some(kind) = self.kind() else {
                break;
            };
            if matches!(kind, TokenKind::RightBracket) {
                break;
            }
            if matches!(kind, TokenKind::Comma) {
                self.bump();
            } else if is_value_start(kind) {
                self.value();
            } else {
                self.error_token();
            }
        }
        self.expect(TokenKind::RightBracket);
        self.close();
    }

    fn inline_table(&mut self)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
        decreases rest(*old(self)), 2nat,
    {
        let ghost start = *self;
        self.open(NodeKind::InlineTable);
        self.bump();
        loop
            invariant
                start == *old(self),
                kept(*self, start, 1),
                start.pos < self.pos,
            decreases rest(*self),
        {
            self.skip_trivia(true);
            let Some(kind) = self.kind() else {
                break;
            };
            if matches!(kind, TokenKind::RightBrace) {
                break;
            }
            if matches!(kind, TokenKind::Comma) {
                self.bump();
            } else if is_key_start(kind) {
                self.key_value();
            } else {
                self.error_token();
            }
        }
        self.expect(TokenKind::RightBrace);
        self.close();
    }

    pub(super) fn key(&mut self)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
            at_key(*old(self)) ==> old(self).pos < final(self).pos,
    {
        let ghost start = *self;
        self.open(NodeKind::Key);
        loop
            invariant
                start == *old(self),
                kept(*self, start, 1),
                at_key(start) ==> start.pos < self.pos || self.pos == start.pos && at_key(*self),
            ensures
                kept(*self, start, 1),
                at_key(start) ==> start.pos < self.pos,
            decreases rest(*self),
        {
            let starting = match self.kind() {
                Some(kind) => is_key_start(kind),
                None => false,
            };
            if !starting {
                break;
            }
            self.bump();
            self.skip_trivia(false);
            if !self.expect(TokenKind::Dot) {
                break;
            }
            self.skip_trivia(false);
        }
        self.close();
    }

    pub(super) fn key_value(&mut self)
        requires
            well(*old(self)),
            at_key(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
        decreases rest(*old(self)), 4nat,
    {
        self.open(NodeKind::KeyValue);
        self.key();
        self.skip_trivia(false);
        if self.expect(TokenKind::Equal) {
            self.skip_trivia(false);
            self.value();
        }
        self.close();
    }
}

}
