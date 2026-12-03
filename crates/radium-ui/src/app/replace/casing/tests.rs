use super::transferred;

#[test]
fn copies_all_capitals() {
    assert_eq!(transferred("CAT", "dog"), "DOG");
    assert_eq!(transferred("X", "yz"), "YZ");
    assert_eq!(transferred("NA_INTEGER", "na_real"), "NA_REAL");
}

#[test]
fn capitalizes_the_initials() {
    assert_eq!(transferred("Cat", "dog"), "Dog");
    assert_eq!(transferred("Big Cat", "small dog"), "Small Dog");
    assert_eq!(transferred("Cat", "dOG"), "DOG");
}

#[test]
fn keeps_other_replacements() {
    assert_eq!(transferred("cat", "Dog"), "Dog");
    assert_eq!(transferred("cAt", "dog"), "dog");
    assert_eq!(transferred("Big cat", "small dog"), "small dog");
    assert_eq!(transferred("1", "two"), "two");
    assert_eq!(transferred("", "two"), "two");
}
