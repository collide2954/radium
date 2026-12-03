use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;
#[cfg(verus_only)]
use vstd::utf8::{is_char_boundary, is_continuation_byte, valid_utf8};

#[cfg(verus_only)]
use self::scan::starts_inside;

use self::keyword::keyword;
use self::operator::operator;
use self::raw::scan_raw;
use self::scan::{Class, in_class, scan_number, scan_quoted, scan_special, skip, skip_until};
use crate::token::{Token, TokenKind};

mod keyword;
mod operator;
mod raw;
mod scan;

#[cfg(test)]
mod tests;

verus! {

broadcast use vstd::utf8::group_utf8_lib;

pub open spec fn covered(tokens: Seq<Token>) -> int
    decreases tokens.len(),
{
    if tokens.len() == 0 {
        0
    } else {
        covered(tokens.drop_last()) + tokens.last().length
    }
}

fn finish(bytes: &[u8], end: usize) -> (result: usize)
    requires
        end <= bytes@.len(),
    ensures
        end <= result <= bytes@.len(),
        result == bytes@.len() || !is_continuation_byte(bytes@[result as int]),
{
    let mut index = end;
    while index < bytes.len() && matches!(bytes[index], 0x80..=0xBF)
        invariant
            end <= index <= bytes@.len(),
        decreases bytes@.len() - index,
    {
        index += 1;
    }
    index
}

fn closed_or(result: (usize, bool), closed: TokenKind, open: TokenKind) -> (outcome: (
    TokenKind,
    usize,
))
    ensures
        outcome.1 == result.0,
{
    if result.1 {
        (closed, result.0)
    } else {
        (open, result.0)
    }
}

fn name(bytes: &[u8], at: usize) -> (result: (TokenKind, usize))
    requires
        starts_inside(bytes@, at as int),
        scan::spec_in_class(Class::Name, bytes@[at as int]),
    ensures
        at < result.1 <= bytes@.len(),
{
    let end = skip(bytes, at, Class::Name);
    (keyword(vstd::slice::slice_subrange(bytes, at, end)), end)
}

fn next_token(bytes: &[u8], at: usize) -> (result: (TokenKind, usize))
    requires
        starts_inside(bytes@, at as int),
    ensures
        at < result.1 <= bytes@.len(),
{
    let byte = bytes[at];
    if in_class(Class::Space, byte) {
        return (TokenKind::Whitespace, skip(bytes, at, Class::Space));
    }
    if in_class(Class::Digit, byte) || (byte == b'.' && at + 1 < bytes.len() && in_class(
        Class::Digit,
        bytes[at + 1],
    )) {
        return (TokenKind::Number, scan_number(bytes, at));
    }
    match byte {
        b'\n' => (TokenKind::LineFeed, at + 1),
        b'#' => (TokenKind::Comment, skip_until(bytes, at, b'\n')),
        b'"' | b'\'' => closed_or(scan_quoted(bytes, at), TokenKind::String, TokenKind::UnclosedString),
        b'`' => closed_or(scan_quoted(bytes, at), TokenKind::QuotedName, TokenKind::UnclosedQuotedName),
        b'%' => closed_or(scan_special(bytes, at), TokenKind::Special, TokenKind::UnclosedSpecial),
        b'_' => (TokenKind::Placeholder, at + 1),
        b'r' | b'R' => match scan_raw(bytes, at) {
            Some(raw) => closed_or(raw, TokenKind::String, TokenKind::UnclosedString),
            None => name(bytes, at),
        },
        _ => if in_class(Class::Name, byte) {
            name(bytes, at)
        } else {
            operator(bytes, at)
        },
    }
}

#[must_use]
pub fn lex(text: &str) -> (tokens: Vec<Token>)
    ensures
        covered(tokens@) == text.spec_bytes().len(),
        forall|index: int| 0 <= index < tokens@.len() ==> #[trigger] tokens@[index].length > 0,
        forall|count: int|
            0 <= count <= tokens@.len() ==> is_char_boundary(
                text.spec_bytes(),
                #[trigger] covered(tokens@.take(count)),
            ),
{
    let bytes = text.as_bytes();
    let mut tokens: Vec<Token> = Vec::new();
    let mut at: usize = 0;
    proof {
        assert(valid_utf8(bytes@));
        assert(tokens@.take(0) =~= tokens@);
    }
    while at < bytes.len()
        invariant
            bytes@ == text.spec_bytes(),
            valid_utf8(bytes@),
            at <= bytes@.len(),
            at == covered(tokens@),
            forall|index: int| 0 <= index < tokens@.len() ==> #[trigger] tokens@[index].length > 0,
            forall|count: int|
                0 <= count <= tokens@.len() ==> is_char_boundary(
                    bytes@,
                    #[trigger] covered(tokens@.take(count)),
                ),
        decreases bytes@.len() - at,
    {
        let (kind, raw_end) = next_token(bytes, at);
        proof {
            assert(starts_inside(bytes@, at as int));
        }
        let end = finish(bytes, raw_end);
        let token = Token { kind, length: end - at };
        proof {
            lemma_push_boundary(bytes@, tokens@, token);
        }
        tokens.push(token);
        at = end;
    }
    proof {
        assert(tokens@.take(tokens@.len() as int) =~= tokens@);
    }
    tokens
}

proof fn lemma_push_boundary(bytes: Seq<u8>, tokens: Seq<Token>, token: Token)
    requires
        valid_utf8(bytes),
        token.length > 0,
        0 <= covered(tokens),
        covered(tokens) + token.length <= bytes.len(),
        covered(tokens) + token.length == bytes.len() || !is_continuation_byte(
            bytes[covered(tokens) + token.length],
        ),
        forall|index: int| 0 <= index < tokens.len() ==> #[trigger] tokens[index].length > 0,
        forall|count: int|
            0 <= count <= tokens.len() ==> is_char_boundary(bytes, #[trigger] covered(tokens.take(count))),
    ensures
        covered(tokens.push(token)) == covered(tokens) + token.length,
        forall|index: int| 0 <= index < tokens.push(token).len() ==> #[trigger] tokens.push(token)[index].length > 0,
        forall|count: int|
            0 <= count <= tokens.push(token).len() ==> is_char_boundary(
                bytes,
                #[trigger] covered(tokens.push(token).take(count)),
            ),
{
    let longer = tokens.push(token);
    assert(longer.drop_last() =~= tokens);
    let end = covered(tokens) + token.length;
    if end == bytes.len() {
        assert(is_char_boundary(bytes, bytes.len() as int));
    } else {
        assert(!is_continuation_byte(bytes[end]));
    }
    assert(is_char_boundary(bytes, end));
    assert forall|index: int| 0 <= index < longer.len() implies #[trigger] longer[index].length > 0 by {
        if index < tokens.len() {
            assert(longer[index] == tokens[index]);
        }
    }
    assert forall|count: int| 0 <= count <= longer.len() implies is_char_boundary(
        bytes,
        #[trigger] covered(longer.take(count)),
    ) by {
        if count <= tokens.len() {
            assert(longer.take(count) =~= tokens.take(count));
        } else {
            assert(longer.take(count) =~= longer);
        }
    }
}

}
