use super::lex;
use crate::token::TokenKind::{self, *};

fn pieces(text: &str) -> Vec<(TokenKind, &str)> {
    let mut start = 0;
    lex(text)
        .into_iter()
        .map(|token| {
            let piece = &text[start..start + token.length];
            start += token.length;
            (token.kind, piece)
        })
        .collect()
}

#[test]
fn reads_a_key_value_line() {
    assert_eq!(
        pieces("name = \"radium\" # app\n"),
        [
            (Bare, "name"),
            (Whitespace, " "),
            (Equal, "="),
            (Whitespace, " "),
            (BasicString, "\"radium\""),
            (Whitespace, " "),
            (Comment, "# app"),
            (LineFeed, "\n"),
        ]
    );
}

#[test]
fn reads_table_headers_and_dotted_keys() {
    assert_eq!(
        pieces("[[a.b]]\n[c]"),
        [
            (LeftBracket, "["),
            (LeftBracket, "["),
            (Bare, "a"),
            (Dot, "."),
            (Bare, "b"),
            (RightBracket, "]"),
            (RightBracket, "]"),
            (LineFeed, "\n"),
            (LeftBracket, "["),
            (Bare, "c"),
            (RightBracket, "]"),
        ]
    );
}

#[test]
fn splits_numbers_and_dates_into_small_tokens() {
    assert_eq!(
        pieces("+1.5e+3 1979-05-27T07:32:00Z"),
        [
            (Plus, "+"),
            (Bare, "1"),
            (Dot, "."),
            (Bare, "5e"),
            (Plus, "+"),
            (Bare, "3"),
            (Whitespace, " "),
            (Bare, "1979-05-27T07"),
            (Colon, ":"),
            (Bare, "32"),
            (Colon, ":"),
            (Bare, "00Z"),
        ]
    );
}

#[test]
fn reads_basic_and_literal_strings() {
    assert_eq!(
        pieces(r#""a\"b" 'c\' "" ''"#),
        [
            (BasicString, r#""a\"b""#),
            (Whitespace, " "),
            (LiteralString, r"'c\'"),
            (Whitespace, " "),
            (BasicString, "\"\""),
            (Whitespace, " "),
            (LiteralString, "''"),
        ]
    );
}

#[test]
fn reads_multiline_strings() {
    assert_eq!(
        pieces("\"\"\"a\n\\\"\"\"b\"\"\"\"\" '''c\n''''"),
        [
            (MultilineBasicString, "\"\"\"a\n\\\"\"\"b\"\"\"\"\""),
            (Whitespace, " "),
            (MultilineLiteralString, "'''c\n''''"),
        ]
    );
}

#[test]
fn stops_open_strings_at_the_line_end() {
    assert_eq!(
        pieces("\"open\n'x\r\n\"\"\"never"),
        [
            (UnclosedString, "\"open"),
            (LineFeed, "\n"),
            (UnclosedString, "'x"),
            (LineFeed, "\r\n"),
            (UnclosedString, "\"\"\"never"),
        ]
    );
    assert_eq!(pieces("'''x"), [(UnclosedString, "'''x")]);
    assert_eq!(pieces("\"a\\"), [(UnclosedString, "\"a\\")]);
}

#[test]
fn reads_punctuation_and_unknown_characters() {
    assert_eq!(
        pieces("{a=[1,2]}\t\r é"),
        [
            (LeftBrace, "{"),
            (Bare, "a"),
            (Equal, "="),
            (LeftBracket, "["),
            (Bare, "1"),
            (Comma, ","),
            (Bare, "2"),
            (RightBracket, "]"),
            (RightBrace, "}"),
            (Whitespace, "\t"),
            (Unknown, "\r"),
            (Whitespace, " "),
            (Unknown, "é"),
        ]
    );
    assert_eq!(pieces("#a\r\n"), [(Comment, "#a"), (LineFeed, "\r\n")]);
}

#[test]
fn covers_random_text() {
    let alphabet = [
        "a", "1", "-", "\"", "'", "\\", "\n", "\r", " ", "#", "é", "[", "=", ".",
    ];
    let mut state: u64 = 0x2545_f491_4f6c_dd1d;
    for _ in 0..500 {
        let mut text = String::new();
        for _ in 0..(state % 40) {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let index = usize::try_from(state % 14).unwrap();
            text.push_str(alphabet[index]);
        }
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let total: usize = lex(&text).iter().map(|token| token.length).sum();
        assert_eq!(total, text.len());
    }
}
