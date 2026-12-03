use vstd::prelude::*;

use super::scan::next_is;
#[cfg(verus_only)]
use super::scan::starts_inside;
use crate::token::TokenKind;

verus! {

fn longest(
    bytes: &[u8],
    at: usize,
    second: u8,
    two: TokenKind,
    one: TokenKind,
) -> (result: (TokenKind, usize))
    requires
        starts_inside(bytes@, at as int),
    ensures
        at < result.1 <= bytes@.len(),
{
    if next_is(bytes, at + 1, second) {
        (two, at + 2)
    } else {
        (one, at + 1)
    }
}

fn less(bytes: &[u8], at: usize) -> (result: (TokenKind, usize))
    requires
        starts_inside(bytes@, at as int),
    ensures
        at < result.1 <= bytes@.len(),
{
    if next_is(bytes, at + 1, b'<') && next_is(bytes, at + 2, b'-') {
        (TokenKind::SuperAssign, at + 3)
    } else if next_is(bytes, at + 1, b'-') {
        (TokenKind::LeftAssign, at + 2)
    } else {
        longest(bytes, at, b'=', TokenKind::LessEqual, TokenKind::Less)
    }
}

fn minus(bytes: &[u8], at: usize) -> (result: (TokenKind, usize))
    requires
        starts_inside(bytes@, at as int),
    ensures
        at < result.1 <= bytes@.len(),
{
    if next_is(bytes, at + 1, b'>') && next_is(bytes, at + 2, b'>') {
        (TokenKind::RightSuperAssign, at + 3)
    } else {
        longest(bytes, at, b'>', TokenKind::RightAssign, TokenKind::Minus)
    }
}

fn colon(bytes: &[u8], at: usize) -> (result: (TokenKind, usize))
    requires
        starts_inside(bytes@, at as int),
    ensures
        at < result.1 <= bytes@.len(),
{
    if next_is(bytes, at + 1, b':') && next_is(bytes, at + 2, b':') {
        (TokenKind::ColonColonColon, at + 3)
    } else if next_is(bytes, at + 1, b':') {
        (TokenKind::ColonColon, at + 2)
    } else {
        longest(bytes, at, b'=', TokenKind::ColonEqual, TokenKind::Colon)
    }
}

fn equal(bytes: &[u8], at: usize) -> (result: (TokenKind, usize))
    requires
        starts_inside(bytes@, at as int),
    ensures
        at < result.1 <= bytes@.len(),
{
    if next_is(bytes, at + 1, b'>') {
        (TokenKind::PipeBind, at + 2)
    } else {
        longest(bytes, at, b'=', TokenKind::EqualEqual, TokenKind::Equal)
    }
}

fn bar(bytes: &[u8], at: usize) -> (result: (TokenKind, usize))
    requires
        starts_inside(bytes@, at as int),
    ensures
        at < result.1 <= bytes@.len(),
{
    if next_is(bytes, at + 1, b'>') {
        (TokenKind::Pipe, at + 2)
    } else {
        longest(bytes, at, b'|', TokenKind::OrOr, TokenKind::Or)
    }
}

fn single(byte: u8) -> TokenKind {
    match byte {
        b'+' => TokenKind::Plus,
        b'/' => TokenKind::Slash,
        b'^' => TokenKind::Power,
        b'~' => TokenKind::Tilde,
        b'?' => TokenKind::Question,
        b'$' => TokenKind::Dollar,
        b'@' => TokenKind::At,
        b'\\' => TokenKind::Lambda,
        b',' => TokenKind::Comma,
        b';' => TokenKind::Semicolon,
        b'(' => TokenKind::LeftParen,
        b')' => TokenKind::RightParen,
        b'{' => TokenKind::LeftBrace,
        b'}' => TokenKind::RightBrace,
        b']' => TokenKind::RightBracket,
        _ => TokenKind::Unknown,
    }
}

pub fn operator(bytes: &[u8], at: usize) -> (result: (TokenKind, usize))
    requires
        starts_inside(bytes@, at as int),
    ensures
        at < result.1 <= bytes@.len(),
{
    match bytes[at] {
        b'<' => less(bytes, at),
        b'-' => minus(bytes, at),
        b':' => colon(bytes, at),
        b'=' => equal(bytes, at),
        b'|' => bar(bytes, at),
        b'>' => longest(bytes, at, b'=', TokenKind::GreaterEqual, TokenKind::Greater),
        b'!' => longest(bytes, at, b'=', TokenKind::NotEqual, TokenKind::Bang),
        b'&' => longest(bytes, at, b'&', TokenKind::AndAnd, TokenKind::And),
        b'*' => longest(bytes, at, b'*', TokenKind::Power, TokenKind::Star),
        b'[' => longest(bytes, at, b'[', TokenKind::LeftDoubleBracket, TokenKind::LeftBracket),
        byte => (single(byte), at + 1),
    }
}

}
