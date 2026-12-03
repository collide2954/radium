use super::top_level_spans;

#[test]
fn finds_each_top_level_expression() {
    let text = "# setup\nlibrary(stats)\n\nf <- function(x) {\n  x + 1\n}\nx\n";
    let spans = top_level_spans(text);
    let pieces: Vec<&str> = spans
        .iter()
        .map(|&(start, end)| &text[start..end])
        .collect();
    assert_eq!(
        pieces,
        ["library(stats)", "f <- function(x) {\n  x + 1\n}", "x"]
    );
}

#[test]
fn splits_expressions_on_one_line() {
    let text = "a <- 1; b <- 2 # two\n";
    let spans = top_level_spans(text);
    let pieces: Vec<&str> = spans
        .iter()
        .map(|&(start, end)| &text[start..end])
        .collect();
    assert_eq!(pieces, ["a <- 1", "b <- 2"]);
}

#[test]
fn finds_nothing_in_blank_text_and_comments() {
    assert_eq!(top_level_spans(""), []);
    assert_eq!(top_level_spans("  \n# only a comment\n"), []);
}

#[test]
fn keeps_an_unclosed_expression() {
    let text = "g <- function() {\n  1\n";
    assert_eq!(top_level_spans(text), [(0, text.len() - 1)]);
}
