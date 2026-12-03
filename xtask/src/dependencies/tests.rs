use super::{Problem, problems};
use crate::{json, toml};

fn metadata(packages: &str) -> json::Value {
    json::parse(&format!("{{\"packages\": [{packages}]}}")).unwrap()
}

fn package(name: &str, dependencies: &str) -> String {
    format!("{{\"name\": \"{name}\", \"dependencies\": [{dependencies}]}}")
}

fn registry(name: &str, requirement: &str) -> String {
    format!(
        "{{\"name\": \"{name}\", \"req\": \"{requirement}\", \"source\": \"registry+https://github.com/rust-lang/crates.io-index\"}}"
    )
}

fn local(name: &str) -> String {
    format!("{{\"name\": \"{name}\", \"req\": \"*\", \"source\": null, \"path\": \"/w/{name}\"}}")
}

fn allowlist(text: &str) -> Vec<toml::Table> {
    toml::parse(text).unwrap()
}

const ICED: &str = "[iced]\nreason = \"the gui\"\nadr = \"0013\"\nrequirement = \"^0.14.0\"\nused_by = [\"radium-ui\"]\n";

#[test]
fn accepts_listed_dependencies() {
    let packages = metadata(&package(
        "radium-ui",
        &[registry("iced", "^0.14.0"), local("radium-text")].join(","),
    ));
    assert_eq!(problems(&packages, &allowlist(ICED)), Vec::new());
}

#[test]
fn finds_an_unlisted_dependency() {
    let packages = metadata(
        &[
            package("radium-ui", &registry("iced", "^0.14.0")),
            package("radium-text", &registry("ropey", "^1.6")),
        ]
        .join(","),
    );
    assert_eq!(
        problems(&packages, &allowlist(ICED)),
        vec![Problem::Unlisted {
            package: "radium-text".to_owned(),
            dependency: "ropey".to_owned(),
        }]
    );
}

#[test]
fn finds_a_user_that_the_entry_does_not_name() {
    let packages = metadata(
        &[
            package("radium-ui", &registry("iced", "^0.14.0")),
            package("radium", &registry("iced", "^0.14.0")),
        ]
        .join(","),
    );
    assert_eq!(
        problems(&packages, &allowlist(ICED)),
        vec![Problem::Unlisted {
            package: "radium".to_owned(),
            dependency: "iced".to_owned(),
        }]
    );
}

#[test]
fn finds_a_different_requirement() {
    let packages = metadata(&package("radium-ui", &registry("iced", "^0.13")));
    assert_eq!(
        problems(&packages, &allowlist(ICED)),
        vec![Problem::Requirement {
            package: "radium-ui".to_owned(),
            dependency: "iced".to_owned(),
            found: "^0.13".to_owned(),
        }]
    );
}

#[test]
fn finds_a_named_user_that_does_not_use_the_dependency() {
    let packages = metadata(&package("radium-ui", ""));
    assert_eq!(
        problems(&packages, &allowlist(ICED)),
        vec![Problem::NotUsed {
            package: "radium-ui".to_owned(),
            dependency: "iced".to_owned(),
        }]
    );
}

#[test]
fn finds_missing_fields() {
    let packages = metadata(&package("radium-ui", &registry("iced", "^0.14.0")));
    let entry = "[iced]\nreason = \"\"\nrequirement = \"^0.14.0\"\nused_by = [\"radium-ui\"]\n";
    assert_eq!(
        problems(&packages, &allowlist(entry)),
        vec![
            Problem::Field {
                dependency: "iced".to_owned(),
                field: "reason",
            },
            Problem::Field {
                dependency: "iced".to_owned(),
                field: "adr",
            },
        ]
    );
}

#[test]
fn finds_entries_without_a_list_of_users() {
    let packages = metadata("");
    let entry = "[iced]\nreason = \"x\"\nadr = \"1\"\nrequirement = \"^0.14.0\"\n";
    assert_eq!(
        problems(&packages, &allowlist(entry)),
        vec![Problem::Field {
            dependency: "iced".to_owned(),
            field: "used_by",
        }]
    );
}

#[test]
fn finds_bad_metadata() {
    let packages = json::parse("{\"packages\": [{\"name\": 1}]}").unwrap();
    assert_eq!(problems(&packages, &[]), vec![Problem::Metadata]);
}

#[test]
fn describes_each_problem() {
    let all = [
        Problem::Metadata,
        Problem::Unlisted {
            package: "a".to_owned(),
            dependency: "b".to_owned(),
        },
        Problem::Requirement {
            package: "a".to_owned(),
            dependency: "b".to_owned(),
            found: "^1".to_owned(),
        },
        Problem::NotUsed {
            package: "a".to_owned(),
            dependency: "b".to_owned(),
        },
        Problem::Field {
            dependency: "b".to_owned(),
            field: "adr",
        },
    ];
    for problem in all {
        assert_ne!(problem.describe(), "");
    }
}
