use radium_face::{Face, Run};

use super::highlight;
use crate::mode::Mode;

fn run(face: Face, length: usize) -> Run {
    Run { face, length }
}

#[test]
fn paints_plain_text_with_one_face() {
    assert_eq!(highlight(Mode::Text, "abc"), [run(Face::Default, 3)]);
    assert_eq!(highlight(Mode::Text, ""), []);
    assert_eq!(
        highlight(Mode::Directory, "  a/\n"),
        [run(Face::Default, 5)]
    );
}

#[test]
fn uses_the_r_and_toml_highlighters() {
    let text = "x <- 1";
    let expected = radium_syntax::highlight::highlight(&radium_syntax::parser::parse(text));
    assert_eq!(highlight(Mode::R, text), expected);
    let text = "a = 1";
    let tree = radium_toml::parser::parse(text);
    let expected = radium_toml::highlight::highlight(&tree, text);
    assert_eq!(highlight(Mode::Toml, text), expected);
}

#[test]
fn paints_r_cells_in_markdown() {
    let text = "# T\n```{r}\nx <- 1\n```\n";
    let runs = highlight(Mode::Markdown, text);
    let inner = radium_syntax::highlight::highlight(&radium_syntax::parser::parse("x <- 1\n"));
    let mut expected = vec![run(Face::Default, 4), run(Face::Comment, 7)];
    expected.extend(inner);
    expected.push(run(Face::Comment, 4));
    assert_eq!(runs, expected);
}

#[test]
fn leaves_other_code_plain() {
    let text = "```py\nx\n```\n";
    assert_eq!(
        highlight(Mode::Markdown, text),
        [
            run(Face::Comment, 6),
            run(Face::Default, 2),
            run(Face::Comment, 4)
        ]
    );
}
