use super::indentation;

fn lines(text: &str) -> Vec<Option<usize>> {
    let mut starts = vec![0];
    starts.extend(text.match_indices('\n').map(|(at, _)| at + 1));
    starts
        .into_iter()
        .map(|start| indentation(text, start))
        .collect()
}

fn all(indents: &[usize]) -> Vec<Option<usize>> {
    indents.iter().map(|indent| Some(*indent)).collect()
}

#[test]
fn keeps_top_level_lines_at_the_margin() {
    assert_eq!(lines("x <- 1\ny"), all(&[0, 0]));
}

#[test]
fn indents_the_body_of_braces() {
    assert_eq!(lines("f <- function() {\nbody\n}"), all(&[0, 2, 0]));
    assert_eq!(lines("if (a) {\nx\n} else {\ny\n}"), all(&[0, 2, 0, 2, 0]));
}

#[test]
fn indents_arguments_after_a_line_break() {
    assert_eq!(lines("foo(\na,\nb\n)"), all(&[0, 2, 2, 0]));
    assert_eq!(lines("foo( # note\na)"), all(&[0, 2]));
}

#[test]
fn aligns_arguments_with_the_first_argument() {
    assert_eq!(lines("foo(a,\nb)"), all(&[0, 4]));
    assert_eq!(lines("x <- \"é\"; foo(a,\nb)"), all(&[0, 14]));
}

#[test]
fn indents_continued_lines() {
    assert_eq!(
        lines("df |>\nfilter(x) |>\nmutate(y)\nz"),
        all(&[0, 2, 2, 0])
    );
    assert_eq!(lines("{\n  x <- a +\nb\n  y\n}"), all(&[0, 2, 4, 2, 0]));
}

#[test]
fn indents_from_the_start_of_the_statement() {
    assert_eq!(
        lines("f <- function(a,\nb) {\nbody\n}"),
        all(&[0, 14, 2, 0])
    );
    assert_eq!(lines("lapply(x, function(i) {\ni + 1\n})"), all(&[0, 2, 0]));
}

#[test]
fn leaves_lines_inside_strings_alone() {
    assert_eq!(lines("x <- \"a\nb\""), [Some(0), None]);
    assert_eq!(indentation("abc", 1), None);
    assert_eq!(indentation("abc", 9), None);
}

#[test]
fn reads_past_strings_and_empty_last_lines() {
    assert_eq!(lines("x <- \"a\nb\"\ny"), [Some(0), None, Some(0)]);
    assert_eq!(lines("{\n"), all(&[0, 2]));
    assert_eq!(lines("{\n   "), all(&[0, 2]));
}

#[test]
fn indents_a_body_without_braces() {
    assert_eq!(lines("if (a)\n  b\nc"), all(&[0, 2, 0]));
    assert_eq!(lines("for (i in x)\n  print(i)"), all(&[0, 2]));
    assert_eq!(lines("if (a) {\n  b\n} else\n  c"), all(&[0, 2, 0, 2]));
    assert_eq!(lines("f <- function(x)\n  x + 1"), all(&[0, 2]));
    assert_eq!(lines("g(a)\nh"), all(&[0, 0]));
}
