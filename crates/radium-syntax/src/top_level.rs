use vstd::prelude::*;

use crate::parser::parse;
use crate::token::TokenKind;
use crate::tree::Entry;

#[cfg(test)]
mod tests;

verus! {

fn is_trivia(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Whitespace | TokenKind::LineFeed | TokenKind::Comment | TokenKind::Semicolon
    )
}

fn flush(spans: &mut Vec<(usize, usize)>, current: Option<(usize, usize)>)
    requires
        forall|at: int| 0 <= at < old(spans).len() ==> #[trigger] old(spans)[at].0 <= old(spans)[at].1,
        current matches Some(span) ==> span.0 <= span.1,
    ensures
        forall|at: int|
            0 <= at < final(spans).len() ==> #[trigger] final(spans)[at].0 <= final(spans)[at].1,
{
    if let Some(span) = current {
        spans.push(span);
    }
}

#[must_use]
pub fn top_level_spans(text: &str) -> (spans: Vec<(usize, usize)>)
    ensures
        forall|index: int| 0 <= index < spans.len() ==> #[trigger] spans[index].0 <= spans[index].1,
{
    let tree = parse(text);
    let entries = tree.entries();
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut current: Option<(usize, usize)> = None;
    let mut depth: usize = 0;
    let mut offset: usize = 0;
    let mut index: usize = 0;
    while index < entries.len()
        invariant
            index <= entries.len(),
            forall|at: int| 0 <= at < spans.len() ==> #[trigger] spans[at].0 <= spans[at].1,
            current matches Some(span) ==> span.0 <= span.1,
            current matches Some(span) ==> span.1 <= offset,
        decreases entries.len() - index,
    {
        match entries[index] {
            Entry::Open(_) => depth = depth.saturating_add(1),
            Entry::Close => {
                depth = depth.saturating_sub(1);
                if depth == 1 {
                    flush(&mut spans, current);
                    current = None;
                }
            },
            Entry::Token(token) => {
                let start = offset;
                offset = offset.saturating_add(token.length);
                if depth >= 1 && !is_trivia(token.kind) {
                    current = match current {
                        Some((first, _)) => Some((first, offset)),
                        None => Some((start, offset)),
                    };
                    if depth == 1 {
                        flush(&mut spans, current);
                        current = None;
                    }
                }
            },
        }
        index += 1;
    }
    spans
}

}
