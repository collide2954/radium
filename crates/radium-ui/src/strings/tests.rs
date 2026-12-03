use super::{Text, english, fill};

#[test]
fn fills_the_placeholders() {
    assert_eq!(
        fill(english(Text::Undefined), &[("keys", "C-x C-q")]),
        "C-x C-q is undefined"
    );
    assert_eq!(fill("{a}{b}{a}", &[("a", "1"), ("b", "2")]), "121");
    assert_eq!(fill("{unknown} {", &[("a", "1")]), "{unknown} {");
}

#[test]
fn has_a_text_for_each_key() {
    for text in Text::ALL {
        assert!(!english(text).is_empty(), "{text:?}");
    }
}
