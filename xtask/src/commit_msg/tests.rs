use super::{Problem, problems};

#[test]
fn accepts_a_plain_subject() {
    assert_eq!(problems("feat: add the rope"), Vec::new());
}

#[test]
fn accepts_a_scope_and_a_trailing_newline() {
    assert_eq!(problems("fix(text): keep the chunks valid\n"), Vec::new());
}

#[test]
fn accepts_each_known_type() {
    for kind in [
        "feat", "fix", "test", "refactor", "perf", "docs", "chore", "build", "ci",
    ] {
        assert_eq!(
            problems(&format!("{kind}: change a thing")),
            Vec::new(),
            "{kind}"
        );
    }
}

#[test]
fn accepts_a_breaking_marker() {
    assert_eq!(
        problems("feat(protocol)!: change the frame header"),
        Vec::new()
    );
}

#[test]
fn ignores_git_comment_lines() {
    let message = "docs: add the glossary\n# Please enter the commit message\n#\n";
    assert_eq!(problems(message), Vec::new());
}

#[test]
fn refuses_an_empty_message() {
    assert_eq!(problems("\n# only a comment\n"), vec![Problem::Empty]);
}

#[test]
fn refuses_a_body() {
    assert_eq!(
        problems("feat: add a thing\n\nmore text"),
        vec![Problem::MoreThanOneLine]
    );
}

#[test]
fn refuses_a_co_author_trailer() {
    let found = problems("feat: add a thing\n\nCo-authored-by: someone <a@b.c>");
    assert!(found.contains(&Problem::CoAuthor));
}

#[test]
fn refuses_a_long_line() {
    let message = format!("feat: {}", "a".repeat(67));
    assert_eq!(problems(&message), vec![Problem::TooLong(73)]);
}

#[test]
fn accepts_a_line_of_exactly_72_characters() {
    let message = format!("feat: {}", "a".repeat(66));
    assert_eq!(problems(&message), Vec::new());
}

#[test]
fn refuses_a_line_without_a_type() {
    assert_eq!(problems("add the rope"), vec![Problem::NoType]);
}

#[test]
fn refuses_an_unknown_type() {
    assert_eq!(
        problems("feature: add the rope"),
        vec![Problem::UnknownType("feature".to_owned())]
    );
}

#[test]
fn refuses_a_bad_scope() {
    assert_eq!(problems("feat(): add the rope"), vec![Problem::BadScope]);
    assert_eq!(
        problems("feat(te xt): add the rope"),
        vec![Problem::BadScope]
    );
    assert_eq!(problems("feat(text: add the rope"), vec![Problem::BadScope]);
}

#[test]
fn refuses_a_missing_subject() {
    assert_eq!(problems("feat:"), vec![Problem::NoSubject]);
    assert_eq!(problems("feat:add"), vec![Problem::NoSubject]);
    assert_eq!(problems("feat:  add"), vec![Problem::NoSubject]);
}

#[test]
fn refuses_upper_case() {
    assert_eq!(problems("feat: add the Rope"), vec![Problem::UpperCase]);
}

#[test]
fn refuses_a_final_period() {
    assert_eq!(
        problems("feat: add the rope."),
        vec![Problem::EndsWithPeriod]
    );
}

#[test]
fn describes_each_problem() {
    let all = [
        Problem::Empty,
        Problem::MoreThanOneLine,
        Problem::TooLong(80),
        Problem::NoType,
        Problem::UnknownType("x".to_owned()),
        Problem::BadScope,
        Problem::NoSubject,
        Problem::UpperCase,
        Problem::EndsWithPeriod,
        Problem::CoAuthor,
    ];
    let texts: Vec<String> = all.iter().map(Problem::describe).collect();
    for text in &texts {
        assert_ne!(text, "");
    }
    assert!(texts[2].contains("80"));
    assert!(texts[4].contains('x'));
}
