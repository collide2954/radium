use std::fmt::Write;

use super::parse;
use crate::lexer::lex;
use crate::token::TokenKind;
use crate::tree::{Entry, tokens_of_entries};

fn render(text: &str) -> String {
    let tree = parse(text);
    let mut at = 0;
    let mut out = String::new();
    let mut fresh = true;
    for entry in tree.entries() {
        match entry {
            Entry::Open(kind) => {
                if !fresh {
                    out.push(' ');
                }
                write!(out, "{kind:?}(").unwrap();
                fresh = true;
            }
            Entry::Close => {
                out.push(')');
                fresh = false;
            }
            Entry::Token(token) => {
                let piece = &text[at..at + token.length];
                at += token.length;
                if !matches!(
                    token.kind,
                    TokenKind::Whitespace | TokenKind::LineFeed | TokenKind::Comment
                ) {
                    if !fresh {
                        out.push(' ');
                    }
                    out.push_str(piece);
                    fresh = false;
                }
            }
        }
    }
    out
}

fn document(text: &str) -> String {
    let rendered = render(text);
    rendered
        .strip_prefix("Document(")
        .and_then(|inner| inner.strip_suffix(')'))
        .unwrap_or(&rendered)
        .to_owned()
}

#[test]
fn reads_a_key_value() {
    assert_eq!(document("a = 1"), "KeyValue(Key(a) = Scalar(1))");
    assert_eq!(render(""), "Document()");
}

#[test]
fn reads_dotted_and_quoted_keys() {
    assert_eq!(
        document("a . b.\"c\" = 'v'"),
        "KeyValue(Key(a . b . \"c\") = Scalar('v'))"
    );
}

#[test]
fn reads_tables_with_their_bodies() {
    assert_eq!(
        document("[t]\nx = 1\n\n[u] # end\n"),
        "Table([ Key(t) ] KeyValue(Key(x) = Scalar(1))) Table([ Key(u) ])"
    );
    assert_eq!(
        document("[[p]]\ny = 2"),
        "ArrayTable([ [ Key(p) ] ] KeyValue(Key(y) = Scalar(2)))"
    );
}

#[test]
fn joins_the_tokens_of_numbers_and_dates() {
    assert_eq!(
        document("d = 1979-05-27 07:32:00Z\nf = +1.5e+3"),
        "KeyValue(Key(d) = Scalar(1979-05-27 07 : 32 : 00Z)) KeyValue(Key(f) = Scalar(+ 1 . 5e + 3))"
    );
}

#[test]
fn reads_arrays() {
    assert_eq!(
        document("x = [1, [2], \"a\",]"),
        "KeyValue(Key(x) = Array([ Scalar(1) , Array([ Scalar(2) ]) , Scalar(\"a\") , ]))"
    );
    assert_eq!(
        document("x = [\n  1, # one\n  2\n]"),
        "KeyValue(Key(x) = Array([ Scalar(1) , Scalar(2) ]))"
    );
}

#[test]
fn reads_inline_tables_over_many_lines() {
    assert_eq!(
        document("t = {\n a = 1,\n b = {c = 2},\n}"),
        "KeyValue(Key(t) = InlineTable({ KeyValue(Key(a) = Scalar(1)) , KeyValue(Key(b) = \
         InlineTable({ KeyValue(Key(c) = Scalar(2)) })) , }))"
    );
}

#[test]
fn keeps_errors_in_error_nodes() {
    assert_eq!(
        document("= 1\na = \nb 2\nc = 1 2"),
        "Error(= 1) KeyValue(Key(a) = Error()) KeyValue(Key(b)) Error(2) \
         KeyValue(Key(c) = Scalar(1)) Error(2)"
    );
    assert_eq!(document("[a\n[]"), "Table([ Key(a)) Table([ Key() ])");
    assert_eq!(
        document("x = [1, }]"),
        "KeyValue(Key(x) = Array([ Scalar(1) , Error(}) ]))"
    );
    assert_eq!(
        document("x = {a = 1 = }"),
        "KeyValue(Key(x) = InlineTable({ KeyValue(Key(a) = Scalar(1)) Error(=) }))"
    );
    assert_eq!(document("x = ["), "KeyValue(Key(x) = Array([))");
}

#[test]
fn survives_deep_nesting() {
    for opener in ["[", "{a=", "[{a="] {
        let text = format!("x = {}", opener.repeat(20_000));
        let tree = parse(&text);
        let total: usize = tokens_of_entries(tree.entries())
            .iter()
            .map(|t| t.length)
            .sum();
        assert_eq!(total, text.len());
    }
}

#[test]
fn keeps_the_tokens_of_random_text() {
    let alphabet = [
        "a", "1", "=", "[", "]", "{", "}", ",", ".", "\"", "'", "\n", " ", "#", "é", "+", ":",
    ];
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    for _ in 0..500 {
        let mut text = String::new();
        for _ in 0..(state % 60) {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            text.push_str(alphabet[usize::try_from(state % 17).unwrap()]);
        }
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let tree = parse(&text);
        assert_eq!(tokens_of_entries(tree.entries()), lex(&text), "{text:?}");
    }
}
