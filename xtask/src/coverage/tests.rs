use super::{Shortfall, Tally, crate_of, shortfalls, tallies};
use crate::json;

fn file(name: &str, lines: (u64, u64), regions: (u64, u64)) -> String {
    format!(
        "{{\"filename\": \"{name}\", \"summary\": {{\"lines\": {{\"count\": {}, \"covered\": {}}}, \"regions\": {{\"count\": {}, \"covered\": {}}}}}}}",
        lines.0, lines.1, regions.0, regions.1
    )
}

fn report(files: &[String]) -> json::Value {
    json::parse(&format!(
        "{{\"data\": [{{\"files\": [{}]}}]}}",
        files.join(",")
    ))
    .unwrap()
}

#[test]
fn finds_the_crate_of_a_file() {
    assert_eq!(
        crate_of("/w/crates/radium-text/src/lib.rs", "/w").as_deref(),
        Some("radium-text")
    );
    assert_eq!(
        crate_of("/w/xtask/src/toml.rs", "/w").as_deref(),
        Some("xtask")
    );
    assert_eq!(
        crate_of("C:\\w\\crates\\radium-text\\src\\lib.rs", "C:\\w").as_deref(),
        Some("radium-text")
    );
    assert_eq!(crate_of("/other/src/lib.rs", "/w"), None);
    assert_eq!(crate_of("/w/build.rs", "/w"), None);
}

#[test]
fn adds_the_files_of_each_crate() {
    let report = report(&[
        file("/w/crates/b/src/lib.rs", (10, 9), (4, 4)),
        file("/w/crates/a/src/lib.rs", (100, 100), (10, 9)),
        file("/w/crates/b/src/x.rs", (10, 10), (6, 5)),
        file("/elsewhere/lib.rs", (5, 0), (5, 0)),
    ]);
    assert_eq!(
        tallies(&report, "/w"),
        vec![
            Tally {
                name: "a".to_owned(),
                lines: (100, 100),
                regions: (10, 9),
            },
            Tally {
                name: "b".to_owned(),
                lines: (20, 19),
                regions: (10, 9),
            },
        ]
    );
}

#[test]
fn finds_crates_below_the_minimum() {
    let all = vec![
        Tally {
            name: "good".to_owned(),
            lines: (100, 95),
            regions: (10, 9),
        },
        Tally {
            name: "bad".to_owned(),
            lines: (1000, 949),
            regions: (100, 89),
        },
        Tally {
            name: "radium-r-sys".to_owned(),
            lines: (10, 0),
            regions: (10, 0),
        },
        Tally {
            name: "empty".to_owned(),
            lines: (0, 0),
            regions: (0, 0),
        },
    ];
    assert_eq!(
        shortfalls(&all),
        vec![
            Shortfall {
                name: "bad".to_owned(),
                kind: "lines",
                tenths: 949,
                minimum: 95,
            },
            Shortfall {
                name: "bad".to_owned(),
                kind: "regions",
                tenths: 890,
                minimum: 90,
            },
        ]
    );
}

#[test]
fn describes_tallies_and_shortfalls() {
    let tally = Tally {
        name: "a".to_owned(),
        lines: (3, 2),
        regions: (0, 0),
    };
    assert_eq!(tally.describe(), "a: lines 66.6%, regions 100.0%");
    let shortfall = Shortfall {
        name: "a".to_owned(),
        kind: "lines",
        tenths: 666,
        minimum: 95,
    };
    assert_eq!(
        shortfall.describe(),
        "a: 66.6% of the lines are covered; the minimum is 95%"
    );
}
