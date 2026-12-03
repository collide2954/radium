use vstd::prelude::*;

use radium_syntax::lexer::lex;
use radium_syntax::token::{Token, TokenKind};

#[cfg(test)]
mod tests;

verus! {

pub const OFFSET: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Open {
    brace: bool,
    base: usize,
    align: Option<usize>,
    fresh: bool,
    head: bool,
}

struct Scan {
    stack: Vec<Open>,
    column: usize,
    line_indent: usize,
    statement: usize,
    fresh_line: bool,
    last: Option<TokenKind>,
    after_head: bool,
}

fn is_operator(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Plus | TokenKind::Minus | TokenKind::Star | TokenKind::Slash | TokenKind::Power
            | TokenKind::Special | TokenKind::Less | TokenKind::Greater | TokenKind::LessEqual
            | TokenKind::GreaterEqual | TokenKind::EqualEqual | TokenKind::NotEqual
            | TokenKind::And | TokenKind::AndAnd | TokenKind::Or | TokenKind::OrOr
            | TokenKind::Tilde | TokenKind::LeftAssign | TokenKind::SuperAssign
            | TokenKind::RightAssign | TokenKind::RightSuperAssign | TokenKind::Equal
            | TokenKind::Pipe | TokenKind::Dollar | TokenKind::At | TokenKind::Question
    )
}

fn is_close(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::RightParen | TokenKind::RightBracket | TokenKind::RightBrace)
}

fn continues(last: Option<TokenKind>) -> bool {
    match last {
        Some(kind) => is_operator(kind) || matches!(kind, TokenKind::Else | TokenKind::Repeat),
        None => false,
    }
}

fn opens_head(last: Option<TokenKind>) -> bool {
    match last {
        Some(kind) => matches!(kind, TokenKind::If | TokenKind::For | TokenKind::While | TokenKind::Function),
        None => false,
    }
}

fn advance(column: usize, bytes: &[u8], from: usize, to: usize) -> usize {
    let mut column = column;
    let mut at = from;
    while at < to && at < bytes.len()
        decreases to - at,
    {
        let byte = bytes[at];
        if byte == b'\n' {
            column = 0;
        } else if byte & 0xC0 != 0x80 {
            column = column.saturating_add(1);
        }
        at += 1;
    }
    column
}

impl Scan {
    fn new() -> Scan {
        Scan {
            stack: Vec::new(),
            column: 0,
            line_indent: 0,
            statement: 0,
            fresh_line: true,
            last: None,
            after_head: false,
        }
    }

    fn continued(&self) -> bool {
        self.after_head || continues(self.last)
    }

    fn inside_parens(&self) -> bool {
        let count = self.stack.len();
        count > 0 && !self.stack[count - 1].brace
    }

    fn start_line(&mut self) {
        let count = self.stack.len();
        if count > 0 {
            let mut top = self.stack[count - 1];
            top.fresh = false;
            self.stack.set(count - 1, top);
        }
        self.column = 0;
        self.line_indent = 0;
        self.fresh_line = true;
    }

    fn mark_first(&mut self) {
        if self.fresh_line {
            self.fresh_line = false;
            if !self.inside_parens() && !self.continued() {
                self.statement = self.line_indent;
            }
        }
        let count = self.stack.len();
        if count > 0 && self.stack[count - 1].fresh {
            let mut top = self.stack[count - 1];
            top.align = Some(self.column);
            top.fresh = false;
            self.stack.set(count - 1, top);
        }
    }

    fn close(&mut self) -> bool {
        match self.stack.pop() {
            Some(closed) => closed.head,
            None => false,
        }
    }

    fn significant(&mut self, kind: TokenKind) {
        self.mark_first();
        let mut after_head = false;
        match kind {
            TokenKind::LeftBrace => {
                let open = Open { brace: true, base: self.statement, align: None, fresh: true, head: false };
                self.stack.push(open);
            },
            TokenKind::LeftParen | TokenKind::LeftBracket | TokenKind::LeftDoubleBracket => {
                let head = kind == TokenKind::LeftParen && opens_head(self.last);
                let open = Open { brace: false, base: self.line_indent, align: None, fresh: true, head };
                self.stack.push(open);
            },
            _ => {
                if is_close(kind) {
                    after_head = self.close();
                }
            },
        }
        self.after_head = after_head;
        self.last = Some(kind);
    }

    fn take(&mut self, token: Token, bytes: &[u8], at: usize, end: usize) {
        match token.kind {
            TokenKind::LineFeed => self.start_line(),
            TokenKind::Whitespace => {
                self.column = advance(self.column, bytes, at, end);
                if self.fresh_line {
                    self.line_indent = self.column;
                }
            },
            TokenKind::Comment => {
                self.column = advance(self.column, bytes, at, end);
            },
            kind => {
                self.significant(kind);
                self.column = advance(self.column, bytes, at, end);
            },
        }
    }

    fn result(&self, first: Option<TokenKind>) -> usize {
        let closing = match first {
            Some(kind) => is_close(kind),
            None => false,
        };
        let count = self.stack.len();
        if count == 0 {
            return if self.continued() { self.statement.saturating_add(OFFSET) } else { 0 };
        }
        let top = self.stack[count - 1];
        if closing {
            top.base
        } else if !top.brace {
            match top.align {
                Some(column) => column,
                None => top.base.saturating_add(OFFSET),
            }
        } else if self.continued() {
            self.statement.saturating_add(OFFSET)
        } else {
            top.base.saturating_add(OFFSET)
        }
    }
}

fn first_kind(tokens: &[Token], index: usize) -> Option<TokenKind> {
    if index < tokens.len() && tokens[index].kind == TokenKind::Whitespace {
        if index + 1 < tokens.len() {
            return Some(tokens[index + 1].kind);
        }
        return None;
    }
    if index < tokens.len() {
        Some(tokens[index].kind)
    } else {
        None
    }
}

#[must_use]
pub fn indentation(text: &str, start: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let tokens = lex(text);
    let mut scan = Scan::new();
    let mut at: usize = 0;
    let mut index: usize = 0;
    while index < tokens.len()
        decreases tokens@.len() - index,
    {
        let token = tokens[index];
        let end = at.checked_add(token.length)?;
        if end > start {
            break;
        }
        scan.take(token, bytes, at, end);
        at = end;
        index += 1;
    }
    if at != start {
        return None;
    }
    Some(scan.result(first_kind(tokens.as_slice(), index)))
}

}
