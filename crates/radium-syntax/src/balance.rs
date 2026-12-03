use vstd::prelude::*;

#[cfg(verus_only)]
use vstd::string::StringSliceAdditionalSpecFns;

use crate::lexer::lex;
use crate::token::{Token, TokenKind};

#[cfg(test)]
mod tests;

verus! {

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stop {
    Premature,
    Unbalanced,
}

fn opening(kind: TokenKind) -> (weight: usize)
    ensures
        weight <= 2,
{
    match kind {
        TokenKind::LeftParen | TokenKind::LeftBrace | TokenKind::LeftBracket => 1,
        TokenKind::LeftDoubleBracket => 2,
        _ => 0,
    }
}

fn is_close(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::RightParen | TokenKind::RightBrace | TokenKind::RightBracket)
}

fn is_atom(kind: TokenKind) -> bool {
    !matches!(
        kind,
        TokenKind::Whitespace | TokenKind::LineFeed | TokenKind::Comment | TokenKind::Plus
            | TokenKind::Minus | TokenKind::Star | TokenKind::Slash | TokenKind::Power
            | TokenKind::Less | TokenKind::Greater | TokenKind::LessEqual
            | TokenKind::GreaterEqual | TokenKind::EqualEqual | TokenKind::NotEqual
            | TokenKind::Bang | TokenKind::And | TokenKind::AndAnd | TokenKind::Or
            | TokenKind::OrOr | TokenKind::Tilde | TokenKind::Question | TokenKind::Colon
            | TokenKind::ColonColon | TokenKind::ColonColonColon | TokenKind::ColonEqual
            | TokenKind::Dollar | TokenKind::At | TokenKind::LeftAssign
            | TokenKind::SuperAssign | TokenKind::RightAssign | TokenKind::RightSuperAssign
            | TokenKind::Equal | TokenKind::Pipe | TokenKind::PipeBind | TokenKind::Lambda
            | TokenKind::Comma | TokenKind::Semicolon | TokenKind::Unknown
    ) && opening(kind) == 0 && !is_close(kind)
}

#[allow(clippy::needless_as_bytes, reason = "Verus specifies as_bytes but not the length of a str")]
fn size_of(text: &str) -> (size: usize)
    ensures
        size == text.spec_bytes().len(),
{
    text.as_bytes().len()
}

fn starts_of(tokens: &[Token]) -> (starts: Vec<usize>)
    ensures
        starts@.len() == tokens@.len(),
{
    let mut starts: Vec<usize> = Vec::new();
    let mut start: usize = 0;
    let mut index: usize = 0;
    while index < tokens.len()
        invariant
            index <= tokens@.len(),
            starts@.len() == index,
        decreases tokens@.len() - index,
    {
        starts.push(start);
        start = start.saturating_add(tokens[index].length);
        index += 1;
    }
    starts
}

pub fn forward_expression(text: &str, from: usize) -> (result: Result<usize, Stop>)
    ensures
        match result {
            Ok(at) => at <= text.spec_bytes().len(),
            Err(_) => true,
        },
{
    let tokens = lex(text);
    let size = size_of(text);
    let mut start: usize = 0;
    let mut depth: usize = 0;
    let mut index: usize = 0;
    while index < tokens.len()
        invariant
            index <= tokens@.len(),
            size == text.spec_bytes().len(),
        decreases tokens@.len() - index,
    {
        let kind = tokens[index].kind;
        let end = start.saturating_add(tokens[index].length);
        index += 1;
        if depth > 0 {
            depth = depth.saturating_add(opening(kind));
            if is_close(kind) {
                depth -= 1;
                if depth == 0 {
                    return Ok(if end < size { end } else { size });
                }
            }
        } else if end > from {
            if opening(kind) > 0 {
                depth = opening(kind);
            } else if is_close(kind) {
                return Err(Stop::Premature);
            } else if is_atom(kind) {
                return Ok(if end < size { end } else { size });
            }
        }
        start = end;
    }
    if depth > 0 {
        Err(Stop::Unbalanced)
    } else {
        Ok(size)
    }
}

pub fn backward_expression(text: &str, from: usize) -> (result: Result<usize, Stop>)
    ensures
        match result {
            Ok(at) => at <= from,
            Err(_) => true,
        },
{
    let tokens = lex(text);
    let starts = starts_of(&tokens);
    let mut depth: usize = 0;
    let mut index: usize = tokens.len();
    while index > 0
        invariant
            index <= tokens@.len(),
            starts@.len() == tokens@.len(),
        decreases index,
    {
        index -= 1;
        let kind = tokens[index].kind;
        let begin = starts[index];
        let weight = opening(kind);
        if depth > 0 {
            if is_close(kind) {
                depth = depth.saturating_add(1);
            } else if weight >= depth {
                return Ok(if begin < from { begin } else { from });
            } else {
                depth -= weight;
            }
        } else if begin < from {
            if is_close(kind) {
                depth = 1;
            } else if weight > 0 {
                return Err(Stop::Premature);
            } else if is_atom(kind) {
                return Ok(begin);
            }
        }
    }
    if depth > 0 {
        Err(Stop::Unbalanced)
    } else {
        Ok(0)
    }
}

pub fn enclosing_group_start(text: &str, from: usize) -> (result: Result<usize, Stop>)
    ensures
        match result {
            Ok(at) => at <= from,
            Err(_) => true,
        },
{
    let tokens = lex(text);
    let starts = starts_of(&tokens);
    let mut depth: usize = 0;
    let mut index: usize = tokens.len();
    while index > 0
        invariant
            index <= tokens@.len(),
            starts@.len() == tokens@.len(),
        decreases index,
    {
        index -= 1;
        let kind = tokens[index].kind;
        let begin = starts[index];
        let end = begin.saturating_add(tokens[index].length);
        let weight = opening(kind);
        if begin >= from {
        } else if kind == TokenKind::String && from < end {
            return Ok(begin);
        } else if is_close(kind) {
            depth = depth.saturating_add(1);
        } else if weight > depth {
            return Ok(begin);
        } else {
            depth -= weight;
        }
    }
    Err(Stop::Unbalanced)
}

pub fn next_group_inside(text: &str, from: usize) -> (result: Result<usize, Stop>)
    ensures
        match result {
            Ok(at) => at <= text.spec_bytes().len(),
            Err(_) => true,
        },
{
    let tokens = lex(text);
    let size = size_of(text);
    let mut start: usize = 0;
    let mut index: usize = 0;
    while index < tokens.len()
        invariant
            index <= tokens@.len(),
            size == text.spec_bytes().len(),
        decreases tokens@.len() - index,
    {
        let kind = tokens[index].kind;
        let end = start.saturating_add(tokens[index].length);
        index += 1;
        if start >= from {
            if opening(kind) > 0 {
                return Ok(if end < size { end } else { size });
            } else if is_close(kind) {
                return Err(Stop::Premature);
            }
        }
        start = end;
    }
    Ok(size)
}

}
