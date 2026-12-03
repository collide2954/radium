use std::path::Path;

use super::{Finding, findings, is_checked};

#[test]
fn checks_rust_and_toml_files_only() {
    assert!(is_checked(Path::new("crates/a/src/lib.rs")));
    assert!(is_checked(Path::new("Cargo.toml")));
    assert!(!is_checked(Path::new("README.md")));
    assert!(!is_checked(Path::new("Cargo.lock")));
}

#[test]
fn finds_comments() {
    let source = "fn a() {}\n// note\n";
    assert_eq!(
        findings(Path::new("a.rs"), source),
        vec![Finding::Comment(2)]
    );
    assert_eq!(
        findings(Path::new("a.toml"), "a = 1 # x\n"),
        vec![Finding::Comment(1)]
    );
}

#[test]
fn finds_long_rust_files() {
    let source = "fn a() {}\n".repeat(401);
    assert_eq!(
        findings(Path::new("a.rs"), &source),
        vec![Finding::TooLong(401)]
    );
    let table = "a = 1\n".repeat(401);
    assert_eq!(findings(Path::new("a.toml"), &table), Vec::new());
}

#[test]
fn describes_findings_with_the_path() {
    let path = Path::new("x/a.rs");
    assert_eq!(Finding::Comment(3).describe(path), "x/a.rs:3: a comment");
    assert_eq!(
        Finding::TooLong(401).describe(path),
        "x/a.rs: 401 lines; the limit is 400"
    );
}
