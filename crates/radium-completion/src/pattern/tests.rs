use super::Pattern;

fn parts(input: &str) -> Vec<(String, bool)> {
    Pattern::new(input)
        .components()
        .iter()
        .map(|part| {
            (
                String::from_utf8(part.bytes.clone()).unwrap(),
                part.insensitive,
            )
        })
        .collect()
}

#[test]
fn splits_the_input_at_spaces() {
    assert_eq!(
        parts("  read  CSV x"),
        [
            ("read".to_owned(), true),
            ("CSV".to_owned(), false),
            ("x".to_owned(), true),
        ]
    );
    assert_eq!(parts("   "), []);
    assert_eq!(parts(""), []);
}

#[test]
fn matches_components_in_any_order() {
    let pattern = Pattern::new("csv read");
    assert!(pattern.matches("read.csv"));
    assert!(pattern.matches("readr::read_csv"));
    assert!(!pattern.matches("read.table"));
    assert!(!pattern.matches("cs"));
    assert!(Pattern::new("").matches("anything"));
}

#[test]
fn uses_smart_case() {
    assert!(Pattern::new("csv").matches("read.CSV"));
    assert!(Pattern::new("CSV").matches("read.CSV"));
    assert!(!Pattern::new("CSV").matches("read.csv"));
    assert!(Pattern::new("été").matches("Été été"));
    assert!(!Pattern::new("été").matches("ÉTÉ"));
}

#[test]
fn matches_at_the_end_of_the_candidate() {
    assert!(Pattern::new("csv").matches("csv"));
    assert!(Pattern::new("sv").matches("csv"));
    assert!(!Pattern::new("csvx").matches("csv"));
}
