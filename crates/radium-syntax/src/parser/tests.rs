use std::fmt::Write;

use super::parse;
use crate::token::TokenKind;
use crate::tree::Entry;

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

fn expression(text: &str) -> String {
    let rendered = render(text);
    rendered
        .strip_prefix("File(")
        .and_then(|inner| inner.strip_suffix(')'))
        .unwrap_or(&rendered)
        .to_owned()
}

#[test]
fn parses_an_assignment() {
    assert_eq!(render("x <- 1\n"), "File(Binary(x <- 1))");
    assert_eq!(render(""), "File()");
}

#[test]
fn follows_the_operator_precedence() {
    assert_eq!(expression("a + b * c"), "Binary(a + Binary(b * c))");
    assert_eq!(expression("a - b - c"), "Binary(Binary(a - b) - c)");
    assert_eq!(expression("a = b <- c"), "Binary(a = Binary(b <- c))");
    assert_eq!(expression("-a^b"), "Unary(- Binary(a ^ b))");
    assert_eq!(expression("-1:3"), "Binary(Unary(- 1) : 3)");
    assert_eq!(expression("!a == b"), "Unary(! Binary(a == b))");
    assert_eq!(expression("a^b^c"), "Binary(a ^ Binary(b ^ c))");
    assert_eq!(expression("y ~ x + z"), "Binary(y ~ Binary(x + z))");
    assert_eq!(expression("a || b && c"), "Binary(a || Binary(b && c))");
    assert_eq!(expression("1 -> x"), "Binary(1 -> x)");
    assert_eq!(expression("a %in% b < c"), "Binary(Binary(a %in% b) < c)");
}

#[test]
fn parses_postfix_operators() {
    assert_eq!(
        expression("a$b[1][[2]]@c"),
        "Extract(DoubleIndex(Index(Extract(a $ b) Arguments([ Argument(1) ])) \
         Arguments([[ Argument(2) ] ])) @ c)"
    );
    assert_eq!(
        expression("pkg::f(x)"),
        "Call(Namespace(pkg :: f) Arguments(( Argument(x) )))"
    );
    assert_eq!(
        expression("x |> f()"),
        "Binary(x |> Call(f Arguments(( ))))"
    );
}

#[test]
fn parses_named_and_empty_arguments() {
    assert_eq!(
        expression("f(a = 1, , b)"),
        "Call(f Arguments(( Argument(a = 1) , , Argument(b) )))"
    );
    assert_eq!(
        expression("f(a\n, 'b' = 2)"),
        "Call(f Arguments(( Argument(a) , Argument('b' = 2) )))"
    );
}

#[test]
fn parses_functions() {
    assert_eq!(
        expression("function(x, y = 2) x + y"),
        "Function(function Parameters(( Parameter(x) , Parameter(y = 2) )) Binary(x + y))"
    );
    assert_eq!(
        expression("\\(x) x"),
        "Function(\\ Parameters(( Parameter(x) )) x)"
    );
}

#[test]
fn parses_control_flow() {
    assert_eq!(expression("if (a) b else c"), "If(if ( a ) b else c)");
    assert_eq!(expression("if (a) b"), "If(if ( a ) b)");
    assert_eq!(
        expression("for (i in 1:10) print(i)"),
        "For(for ( i in Binary(1 : 10) ) Call(print Arguments(( Argument(i) ))))"
    );
    assert_eq!(
        expression("while (TRUE) break"),
        "While(while ( TRUE ) break)"
    );
    assert_eq!(
        expression("repeat { next }"),
        "Repeat(repeat Brace({ next }))"
    );
    assert_eq!(
        expression("{\n if (a) b\n else c\n}"),
        "Brace({ If(if ( a ) b else c) })"
    );
}

#[test]
fn uses_line_feeds_as_separators() {
    assert_eq!(render("a\nb; c"), "File(a b ; c)");
    assert_eq!(render("{\n a\n b\n}"), "File(Brace({ a b }))");
    assert_eq!(render("a +\n b"), "File(Binary(a + b))");
    assert_eq!(render("(a\n+ b)"), "File(Paren(( Binary(a + b) )))");
    assert_eq!(render("f\n(x)"), "File(f Paren(( x )))");
}

#[test]
fn keeps_going_after_errors() {
    assert_eq!(render(")"), "File(Error()))");
    assert_eq!(render("a +"), "File(Binary(a + Error()))");
    assert_eq!(render("(a"), "File(Paren(( a))");
    assert_eq!(render("{ a"), "File(Brace({ a))");
    assert_eq!(
        render("f(a })"),
        "File(Call(f Arguments(( Argument(a))) Error(}) Error()))"
    );
    assert_eq!(render("else 1"), "File(Error(else) 1)");
    assert_eq!(
        render("x[[1]"),
        "File(DoubleIndex(x Arguments([[ Argument(1) ])))"
    );
}

#[test]
fn keeps_each_token_of_random_text() {
    let alphabet = [
        "a", "1", " ", "\n", "(", ")", "{", "}", "[", "[[", "]", ",", ";", "+", "-", "<-", "=",
        "if", "else", "function", "for", "in", "while", "repeat", "$", "::", "~", "!", "'s'",
        "#c\n", "\\",
    ];
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..3000 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let mut text = String::new();
        for _ in 0..state % 30 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            text.push_str(alphabet[usize::try_from(state % 31).unwrap()]);
        }
        let tree = parse(&text);
        let mut depth: i64 = 0;
        let mut length = 0;
        for entry in tree.entries() {
            match entry {
                Entry::Open(_) => depth += 1,
                Entry::Close => depth -= 1,
                Entry::Token(token) => length += token.length,
            }
            assert!(depth >= 0, "{text:?}");
        }
        assert_eq!(depth, 0, "{text:?}");
        assert_eq!(length, text.len(), "{text:?}");
    }
}

fn token_length(text: &str) -> usize {
    parse(text)
        .entries()
        .iter()
        .map(|entry| match entry {
            Entry::Token(token) => token.length,
            _ => 0,
        })
        .sum()
}

#[test]
fn survives_deep_nesting() {
    for piece in ["(", "{", "-", "a^", "f(", "if (a) ", "function() ", "x[["] {
        let text = piece.repeat(50_000);
        assert_eq!(token_length(&text), text.len(), "{piece}");
    }
}

#[test]
fn marks_the_text_past_the_nesting_limit() {
    let text = format!("{}1{}", "(".repeat(300), ")".repeat(300));
    let rendered = render(&text);
    assert!(rendered.contains("Error("));
    assert_eq!(token_length(&text), text.len());
}
