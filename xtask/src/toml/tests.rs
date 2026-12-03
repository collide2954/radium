use super::{Error, Item, Table, parse};

fn text(value: &str) -> Item {
    Item::Text(value.to_owned())
}

#[test]
fn reads_tables_with_entries() {
    let source = "top = 1\n\n[iced]\nrequirement = \"^0.14.0\"\nused_by = [\"radium-ui\", 'radium']\nok = true\n";
    let expected = vec![
        Table {
            name: String::new(),
            entries: vec![("top".to_owned(), Item::Integer(1))],
        },
        Table {
            name: "iced".to_owned(),
            entries: vec![
                ("requirement".to_owned(), text("^0.14.0")),
                (
                    "used_by".to_owned(),
                    Item::List(vec!["radium-ui".to_owned(), "radium".to_owned()]),
                ),
                ("ok".to_owned(), Item::Bool(true)),
            ],
        },
    ];
    assert_eq!(parse(source), Ok(expected));
}

#[test]
fn reads_lists_over_many_lines() {
    let source = "[a]\nlist = [\n  \"x\",\n  \"y\",\n]\nafter = false\n";
    let tables = parse(source).unwrap();
    assert_eq!(
        tables[1].get("list"),
        Some(&Item::List(vec!["x".to_owned(), "y".to_owned()]))
    );
    assert_eq!(tables[1].get("after"), Some(&Item::Bool(false)));
}

#[test]
fn reads_escapes_and_dotted_table_names() {
    let tables =
        parse("[package.metadata.verus]\nverify = true\nname = \"a\\\"b\\\\c\\n\\t\"\n").unwrap();
    assert_eq!(tables[1].name, "package.metadata.verus");
    assert_eq!(tables[1].get("name"), Some(&text("a\"b\\c\n\t")));
    assert_eq!(tables[1].get("missing"), None);
}

#[test]
fn gives_typed_access() {
    assert_eq!(text("a").as_text(), Some("a"));
    assert_eq!(Item::Bool(true).as_text(), None);
    assert_eq!(
        Item::List(vec!["a".to_owned()]).as_list(),
        Some(&["a".to_owned()][..])
    );
    assert_eq!(text("a").as_list(), None);
}

#[test]
fn reports_errors_with_their_line() {
    assert_eq!(
        parse("[a\n"),
        Err(Error {
            line: 1,
            message: "bad table header"
        })
    );
    assert_eq!(parse("a = 1\nb\n").map_err(|e| e.line), Err(2));
    assert_eq!(
        parse("a = \"open\n").map_err(|e| e.message),
        Err("unclosed string")
    );
    assert_eq!(
        parse("a = [\"x\"\n").map_err(|e| e.message),
        Err("unclosed list")
    );
    assert_eq!(
        parse("a = [1]\n").map_err(|e| e.message),
        Err("a list holds strings only")
    );
    assert_eq!(parse("a = nope\n").map_err(|e| e.message), Err("bad value"));
    assert_eq!(
        parse("a = \"x\" y\n").map_err(|e| e.message),
        Err("text after the value")
    );
    assert_eq!(parse(" = 1\n").map_err(|e| e.message), Err("bad key"));
    assert_eq!(
        parse("a = \"\\q\"\n").map_err(|e| e.message),
        Err("bad escape")
    );
}

#[test]
fn describes_an_error_with_its_line() {
    let error = Error {
        line: 3,
        message: "bad value",
    };
    assert_eq!(error.describe(), "bad value on line 3");
}
