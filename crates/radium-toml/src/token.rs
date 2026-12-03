use vstd::prelude::*;

verus! {

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TokenKind {
    Whitespace,
    LineFeed,
    Comment,
    Bare,
    BasicString,
    LiteralString,
    MultilineBasicString,
    MultilineLiteralString,
    UnclosedString,
    Dot,
    Equal,
    Comma,
    Plus,
    Colon,
    LeftBracket,
    RightBracket,
    LeftBrace,
    RightBrace,
    Unknown,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub length: usize,
}

}
