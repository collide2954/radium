use super::{
    Stop, backward_expression, enclosing_group_start, forward_expression, next_group_inside,
};

fn ends(text: &str) -> Vec<usize> {
    let mut at = 0;
    let mut out = Vec::new();
    while let Ok(next) = forward_expression(text, at) {
        if next == at {
            break;
        }
        out.push(next);
        at = next;
    }
    out
}

#[test]
fn moves_over_names_strings_and_groups() {
    assert_eq!(ends("f(x, y) + \"a b\" # c\nz"), [1, 7, 15, 21]);
    assert_eq!(ends("x[[1]] {a}"), [1, 6, 10]);
    assert_eq!(ends(""), Vec::<usize>::new());
}

#[test]
fn starts_inside_a_name_and_skips_operators() {
    assert_eq!(forward_expression("alpha <- 1", 2), Ok(5));
    assert_eq!(forward_expression("alpha <- 1", 5), Ok(10));
    assert_eq!(forward_expression("x +  ", 1), Ok(5));
}

#[test]
fn stops_at_a_closing_or_an_open_group() {
    assert_eq!(forward_expression("(a) )", 3), Err(Stop::Premature));
    assert_eq!(forward_expression("f(a", 1), Err(Stop::Unbalanced));
    assert_eq!(backward_expression("( (a)", 1), Err(Stop::Premature));
    assert_eq!(backward_expression("a)", 2), Err(Stop::Unbalanced));
}

#[test]
fn moves_back_over_names_and_groups() {
    let text = "f(x, y) + \"a b\" # c\nz";
    assert_eq!(backward_expression(text, text.len()), Ok(20));
    assert_eq!(backward_expression(text, 20), Ok(10));
    assert_eq!(backward_expression(text, 10), Ok(1));
    assert_eq!(backward_expression(text, 1), Ok(0));
    assert_eq!(backward_expression(text, 0), Ok(0));
    assert_eq!(backward_expression("x[[1]]", 6), Ok(1));
    assert_eq!(backward_expression("alpha", 3), Ok(0));
}

#[test]
fn finds_the_start_of_the_enclosing_group() {
    assert_eq!(enclosing_group_start("f(a, g(b), c)", 11), Ok(1));
    assert_eq!(enclosing_group_start("f(a, g(b), c)", 7), Ok(6));
    assert_eq!(enclosing_group_start("x[[1]]", 4), Ok(1));
    assert_eq!(enclosing_group_start("f(\"a b\")", 4), Ok(2));
    assert_eq!(enclosing_group_start("a + b", 3), Err(Stop::Unbalanced));
}

#[test]
fn goes_into_the_next_group() {
    assert_eq!(next_group_inside("x <- f(a, (b))", 0), Ok(7));
    assert_eq!(next_group_inside("x <- f(a, (b))", 7), Ok(11));
    assert_eq!(next_group_inside("f(a) b", 3), Err(Stop::Premature));
    assert_eq!(next_group_inside("a b", 1), Ok(3));
}
