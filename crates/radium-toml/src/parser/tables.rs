use vstd::prelude::*;

#[cfg(verus_only)]
use super::{kept, rest, well};

use super::{Parser, is_key_start};
use crate::token::TokenKind;
use crate::tree::NodeKind;

verus! {

impl Parser<'_> {
    fn at_line_end(&self) -> (result: bool)
        ensures
            !result ==> self.pos < self.tokens@.len(),
    {
        matches!(self.kind(), Some(TokenKind::LineFeed) | None)
    }

    fn line_rest(&mut self)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
    {
        self.skip_trivia(false);
        if self.at_line_end() {
            return;
        }
        let ghost start = *self;
        self.open(NodeKind::Error);
        while !self.at_line_end()
            invariant
                kept(*self, start, 1),
            decreases rest(*self),
        {
            self.bump();
        }
        self.close();
    }

    fn statement(&mut self, kind: TokenKind)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
            kind == old(self).tokens@[old(self).pos as int].kind,
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
    {
        if is_key_start(kind) {
            self.key_value();
            self.line_rest();
        } else {
            let ghost start = *self;
            self.open(NodeKind::Error);
            self.bump();
            self.line_rest_inside(Ghost(start));
            self.close();
        }
    }

    fn line_rest_inside(&mut self, Ghost(start): Ghost<Parser>)
        requires
            kept(*old(self), start, 1),
        ensures
            kept(*final(self), start, 1),
            old(self).pos <= final(self).pos,
    {
        while !self.at_line_end()
            invariant
                kept(*self, start, 1),
                old(self).pos <= self.pos,
            decreases rest(*self),
        {
            self.bump();
        }
    }

    fn body(&mut self)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
    {
        let ghost start = *self;
        loop
            invariant
                kept(*self, start, 0),
            decreases rest(*self),
        {
            self.skip_trivia(true);
            let Some(kind) = self.kind() else {
                break;
            };
            if matches!(kind, TokenKind::LeftBracket) {
                break;
            }
            self.statement(kind);
        }
    }

    fn table(&mut self)
        requires
            well(*old(self)),
            old(self).pos < old(self).tokens@.len(),
        ensures
            kept(*final(self), *old(self), 0),
            old(self).pos < final(self).pos,
    {
        let array = matches!(self.kind_at(self.pos + 1), Some(TokenKind::LeftBracket));
        self.open(
            if array {
                NodeKind::ArrayTable
            } else {
                NodeKind::Table
            },
        );
        self.bump();
        if array {
            self.expect(TokenKind::LeftBracket);
        }
        self.skip_trivia(false);
        self.key();
        if self.expect(TokenKind::RightBracket) && array {
            self.expect(TokenKind::RightBracket);
        }
        self.line_rest();
        self.body();
        self.close();
    }

    pub(super) fn document(&mut self)
        requires
            well(*old(self)),
        ensures
            kept(*final(self), *old(self), 0),
            final(self).pos == final(self).tokens@.len(),
    {
        let ghost start = *self;
        self.open(NodeKind::Document);
        self.body();
        while self.pos < self.tokens.len()
            invariant
                kept(*self, start, 1),
            decreases rest(*self),
        {
            self.table();
        }
        self.close();
    }
}

}
