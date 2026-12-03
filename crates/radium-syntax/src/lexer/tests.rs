use super::lex;
use crate::token::TokenKind::{self, *};

fn pieces(text: &str) -> Vec<(TokenKind, &str)> {
    let mut at = 0;
    lex(text)
        .iter()
        .map(|token| {
            let piece = &text[at..at + token.length];
            at += token.length;
            (token.kind, piece)
        })
        .collect()
}

fn solid(text: &str) -> Vec<(TokenKind, &str)> {
    pieces(text)
        .into_iter()
        .filter(|(kind, _)| *kind != Whitespace)
        .collect()
}

#[test]
fn lexes_an_assignment() {
    assert_eq!(
        pieces("x <- 1L\n"),
        [
            (Name, "x"),
            (Whitespace, " "),
            (LeftAssign, "<-"),
            (Whitespace, " "),
            (Number, "1L"),
            (LineFeed, "\n")
        ]
    );
}

#[test]
fn lexes_the_keywords() {
    let text = "if else repeat while function for in next break TRUE FALSE NULL Inf NaN NA \
                NA_integer_ NA_real_ NA_character_ NA_complex_ iff";
    let kinds: Vec<TokenKind> = solid(text).into_iter().map(|(kind, _)| kind).collect();
    assert_eq!(
        kinds,
        [
            If, Else, Repeat, While, Function, For, In, Next, Break, True, False, Null, Inf, NaN,
            Na, Na, Na, Na, Na, Name
        ]
    );
}

#[test]
fn lexes_names() {
    assert_eq!(
        solid(".x ..1 ... x.y_z é1 `a b` `a\\`b` _"),
        [
            (Name, ".x"),
            (Name, "..1"),
            (Name, "..."),
            (Name, "x.y_z"),
            (Name, "é1"),
            (QuotedName, "`a b`"),
            (QuotedName, "`a\\`b`"),
            (Placeholder, "_")
        ]
    );
    assert_eq!(pieces("`ab"), [(UnclosedQuotedName, "`ab")]);
}

#[test]
fn lexes_numbers() {
    let text = "1 1.5 .5 1e10 1e-3 1E+2 0x1F 0X1p3 0x1.8P-1 2i 100L 1. 5e";
    assert_eq!(
        solid(text),
        [
            (Number, "1"),
            (Number, "1.5"),
            (Number, ".5"),
            (Number, "1e10"),
            (Number, "1e-3"),
            (Number, "1E+2"),
            (Number, "0x1F"),
            (Number, "0X1p3"),
            (Number, "0x1.8P-1"),
            (Number, "2i"),
            (Number, "100L"),
            (Number, "1."),
            (Number, "5"),
            (Name, "e")
        ]
    );
}

#[test]
fn lexes_strings() {
    assert_eq!(
        solid(r#"'a' "a\"b" "é\n" 'it''s'"#),
        [
            (String, "'a'"),
            (String, r#""a\"b""#),
            (String, "\"é\\n\""),
            (String, "'it'"),
            (String, "'s'")
        ]
    );
    assert_eq!(pieces("\"abc"), [(UnclosedString, "\"abc")]);
    assert_eq!(pieces("'ab\\"), [(UnclosedString, "'ab\\")]);
}

#[test]
fn lexes_raw_strings() {
    assert_eq!(
        solid(r#"r"(a"b)" R'--[x]-']--' r"{}" r"[)]""#),
        [
            (String, r#"r"(a"b)""#),
            (String, "R'--[x]-']--'"),
            (String, r#"r"{}""#),
            (String, r#"r"[)]""#)
        ]
    );
    assert_eq!(pieces(r#"r"(a]""#), [(UnclosedString, r#"r"(a]""#)]);
    assert_eq!(
        solid(r#"r"x" r"#),
        [(Name, "r"), (String, r#""x""#), (Name, "r")]
    );
}

#[test]
fn lexes_comments_and_line_feeds() {
    assert_eq!(
        pieces("# hé\r\nx#"),
        [
            (Comment, "# hé\r"),
            (LineFeed, "\n"),
            (Name, "x"),
            (Comment, "#")
        ]
    );
    assert_eq!(
        pieces("a\r\n\tb"),
        [
            (Name, "a"),
            (Whitespace, "\r"),
            (LineFeed, "\n"),
            (Whitespace, "\t"),
            (Name, "b")
        ]
    );
}

#[test]
fn lexes_the_special_operators() {
    assert_eq!(
        solid("%in% %% %/% %a\n"),
        [
            (Special, "%in%"),
            (Special, "%%"),
            (Special, "%/%"),
            (UnclosedSpecial, "%a"),
            (LineFeed, "\n")
        ]
    );
    assert_eq!(pieces("%ab"), [(UnclosedSpecial, "%ab")]);
}

#[test]
fn lexes_the_operators() {
    let text = "+ - * / ^ ** < > <= >= == != ! & && | || ~ ? : :: ::: := $ @ <- <<- -> ->> \
                = |> => \\ , ; ( ) { } [ [[ ]";
    let kinds: Vec<TokenKind> = solid(text).into_iter().map(|(kind, _)| kind).collect();
    assert_eq!(
        kinds,
        [
            Plus,
            Minus,
            Star,
            Slash,
            Power,
            Power,
            Less,
            Greater,
            LessEqual,
            GreaterEqual,
            EqualEqual,
            NotEqual,
            Bang,
            And,
            AndAnd,
            Or,
            OrOr,
            Tilde,
            Question,
            Colon,
            ColonColon,
            ColonColonColon,
            ColonEqual,
            Dollar,
            At,
            LeftAssign,
            SuperAssign,
            RightAssign,
            RightSuperAssign,
            Equal,
            Pipe,
            PipeBind,
            Lambda,
            Comma,
            Semicolon,
            LeftParen,
            RightParen,
            LeftBrace,
            RightBrace,
            LeftBracket,
            LeftDoubleBracket,
            RightBracket
        ]
    );
}

#[test]
fn marks_unknown_bytes() {
    assert_eq!(pieces("\u{1}x"), [(Unknown, "\u{1}"), (Name, "x")]);
    assert_eq!(lex(""), Vec::new());
}

#[test]
fn keeps_each_byte_of_random_text() {
    let alphabet: Vec<char> = "ab1.e_x\"'`r(-[{}])%#\\\n\r\t <>=!&|:é😀".chars().collect();
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    for _ in 0..2000 {
        let mut text = std::string::String::new();
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let length = state % 40;
        for _ in 0..length {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let index = usize::try_from(state % alphabet.len() as u64).unwrap();
            text.push(alphabet[index]);
        }
        let joined: std::string::String = pieces(&text).iter().map(|(_, piece)| *piece).collect();
        assert_eq!(joined, text);
        assert!(lex(&text).iter().all(|token| token.length > 0));
    }
}

#[test]
fn ends_a_token_after_continuation_bytes() {
    assert_eq!(super::finish(&[b'a', 0x80, 0xBF, b'b'], 1), 3);
    assert_eq!(super::finish(&[b'a', 0x80], 1), 2);
    assert_eq!(super::finish(b"ab", 1), 1);
}
