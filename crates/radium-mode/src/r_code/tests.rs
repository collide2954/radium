use super::r_code_span;
use crate::mode::Mode;

const DOCUMENT: &str = "# T\n\n```{r}\nx <- 1\n```\n\n```python\ny\n```\n";

#[test]
fn finds_the_r_cell_around_an_offset() {
    assert_eq!(r_code_span(Mode::Markdown, DOCUMENT, 14), Some((12, 19)));
    assert_eq!(r_code_span(Mode::Markdown, DOCUMENT, 12), Some((12, 19)));
    assert_eq!(r_code_span(Mode::Markdown, DOCUMENT, 19), None);
    assert_eq!(r_code_span(Mode::Markdown, DOCUMENT, 2), None);
    assert_eq!(r_code_span(Mode::Markdown, DOCUMENT, 35), None);
    assert_eq!(r_code_span(Mode::Markdown, DOCUMENT, 99), None);
    assert_eq!(r_code_span(Mode::Markdown, "```{r}\nx", 8), Some((7, 8)));
}

#[test]
fn takes_the_whole_text_in_r_and_nothing_elsewhere() {
    assert_eq!(r_code_span(Mode::R, "ab", 1), Some((0, 2)));
    assert_eq!(r_code_span(Mode::R, "ab", 3), None);
    assert_eq!(r_code_span(Mode::Toml, "ab", 1), None);
    assert_eq!(r_code_span(Mode::Text, "ab", 1), None);
}
