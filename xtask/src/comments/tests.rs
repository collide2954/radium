use std::path::Path;

use super::{Language, language_of, rust_comment_lines, toml_comment_lines};

#[test]
fn finds_line_comments() {
    assert_eq!(
        rust_comment_lines("fn a() {}\n// note\nfn b() {}\n"),
        vec![2]
    );
}

#[test]
fn finds_doc_comments() {
    assert_eq!(
        rust_comment_lines("/// doc\n//! inner\nfn a() {}\n"),
        vec![1, 2]
    );
}

#[test]
fn finds_nested_block_comments() {
    let source = "fn a() {}\n/* one /* two */\nstill */ fn b() {}\n/* x */";
    assert_eq!(rust_comment_lines(source), vec![2, 4]);
}

#[test]
fn finds_doc_attributes() {
    let source = "#[doc = \"x\"]\nfn a() {}\n#![doc(hidden)]\n# [ doc = \"y\" ]\n";
    assert_eq!(rust_comment_lines(source), vec![1, 3, 4]);
}

#[test]
fn ignores_other_attributes() {
    let source = "#[derive(Debug)]\n#![allow(dead_code, reason = \"x\")]\n#[docs]\n";
    assert_eq!(rust_comment_lines(source), Vec::<usize>::new());
}

#[test]
fn ignores_slashes_in_strings() {
    let source = "let a = \"http://x // y /* z\";\nlet b = \"\\\"//\";\n";
    assert_eq!(rust_comment_lines(source), Vec::<usize>::new());
}

#[test]
fn ignores_slashes_in_raw_strings() {
    let source = "let a = r#\"a \"// b\" /* c\"#;\nlet b = r\"//\";\n// real\n";
    assert_eq!(rust_comment_lines(source), vec![3]);
}

#[test]
fn ignores_slashes_in_byte_and_c_strings() {
    let source = "let a = b\"//\";\nlet b = br#\"//\"#;\nlet c = c\"//\";\nlet d = cr\"/*\";\n";
    assert_eq!(rust_comment_lines(source), Vec::<usize>::new());
}

#[test]
fn ignores_quotes_in_char_literals() {
    let source = "let a = '\"';\nlet b = '\\'';\nlet c = b'\"';\n// real\n";
    assert_eq!(rust_comment_lines(source), vec![4]);
}

#[test]
fn reads_lifetimes_as_lifetimes() {
    let source = "fn a<'x>(v: &'x str) -> &'x str { v }\n// real\nlet q = \"'\";\n";
    assert_eq!(rust_comment_lines(source), vec![2]);
}

#[test]
fn reads_raw_identifiers_as_identifiers() {
    let source = "let r#type = 1;\nlet s = \"//\";\n";
    assert_eq!(rust_comment_lines(source), Vec::<usize>::new());
}

#[test]
fn counts_lines_inside_strings() {
    let source = "let a = \"one\ntwo\";\n// three\n";
    assert_eq!(rust_comment_lines(source), vec![3]);
}

#[test]
fn reads_unicode_char_literals() {
    let source = "let a = 'é';\nlet b = '\\u{1F600}';\n// real\n";
    assert_eq!(rust_comment_lines(source), vec![3]);
}

#[test]
fn reads_division_as_code() {
    assert_eq!(rust_comment_lines("let a = 4 / 2;\n"), Vec::<usize>::new());
}

#[test]
fn survives_unclosed_text() {
    assert_eq!(rust_comment_lines("let a = \"open"), Vec::<usize>::new());
    assert_eq!(rust_comment_lines("/* open"), vec![1]);
    assert_eq!(rust_comment_lines("let a = r#\"open"), Vec::<usize>::new());
    assert_eq!(rust_comment_lines("let a = '\\"), Vec::<usize>::new());
}

#[test]
fn finds_toml_comments() {
    let source = "# top\n[a]\nb = 1 # tail\nc = \"#\"\nd = '#'\n";
    assert_eq!(toml_comment_lines(source), vec![1, 3]);
}

#[test]
fn ignores_hashes_in_toml_multiline_strings() {
    let source = "a = \"\"\"\n# no\n\"\"\"\nb = '''\n# no\n'''\nc = \"\\\"#\"\n# yes\n";
    assert_eq!(toml_comment_lines(source), vec![8]);
}

#[test]
fn finds_the_language_of_a_path() {
    assert_eq!(language_of(Path::new("src/lib.rs")), Some(Language::Rust));
    assert_eq!(language_of(Path::new("Cargo.toml")), Some(Language::Toml));
    assert_eq!(language_of(Path::new("README.md")), None);
    assert_eq!(language_of(Path::new("Makefile")), None);
}
