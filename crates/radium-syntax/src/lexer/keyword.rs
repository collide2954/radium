use vstd::prelude::*;

use crate::token::TokenKind;

verus! {

pub fn keyword(word: &[u8]) -> TokenKind {
    if word == b"if".as_slice() {
        TokenKind::If
    } else if word == b"else".as_slice() {
        TokenKind::Else
    } else if word == b"repeat".as_slice() {
        TokenKind::Repeat
    } else if word == b"while".as_slice() {
        TokenKind::While
    } else if word == b"function".as_slice() {
        TokenKind::Function
    } else if word == b"for".as_slice() {
        TokenKind::For
    } else if word == b"in".as_slice() {
        TokenKind::In
    } else if word == b"next".as_slice() {
        TokenKind::Next
    } else if word == b"break".as_slice() {
        TokenKind::Break
    } else {
        constant(word)
    }
}

fn constant(word: &[u8]) -> TokenKind {
    if word == b"TRUE".as_slice() {
        TokenKind::True
    } else if word == b"FALSE".as_slice() {
        TokenKind::False
    } else if word == b"NULL".as_slice() {
        TokenKind::Null
    } else if word == b"Inf".as_slice() {
        TokenKind::Inf
    } else if word == b"NaN".as_slice() {
        TokenKind::NaN
    } else if word == b"NA".as_slice() || word == b"NA_integer_".as_slice() || word
        == b"NA_real_".as_slice() || word == b"NA_character_".as_slice() || word
        == b"NA_complex_".as_slice() {
        TokenKind::Na
    } else {
        TokenKind::Name
    }
}

}
