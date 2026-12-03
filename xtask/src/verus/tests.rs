use super::verified_packages;
use crate::json;

#[test]
fn finds_the_packages_that_verus_verifies() {
    let metadata = json::parse(
        "{\"packages\": [
            {\"name\": \"radium-text\", \"metadata\": {\"verus\": {\"verify\": true}}},
            {\"name\": \"radium-ui\", \"metadata\": null},
            {\"name\": \"radium-toml\", \"metadata\": {\"verus\": {\"verify\": false}}},
            {\"name\": \"radium-codec\", \"metadata\": {\"verus\": {\"verify\": true}}}
        ]}",
    )
    .unwrap();
    assert_eq!(
        verified_packages(&metadata),
        vec!["radium-text".to_owned(), "radium-codec".to_owned()]
    );
}

#[test]
fn gives_no_packages_for_bad_metadata() {
    assert_eq!(
        verified_packages(&json::parse("[]").unwrap()),
        Vec::<String>::new()
    );
}
