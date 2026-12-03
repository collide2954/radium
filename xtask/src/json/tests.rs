use super::{Error, Value, parse};

fn text(value: &str) -> Value {
    Value::String(value.to_owned())
}

#[test]
fn reads_literals() {
    assert_eq!(parse("null"), Ok(Value::Null));
    assert_eq!(parse(" true "), Ok(Value::Bool(true)));
    assert_eq!(parse("false"), Ok(Value::Bool(false)));
}

#[test]
fn reads_numbers() {
    assert_eq!(parse("-12.5e3"), Ok(Value::Number("-12.5e3".to_owned())));
    assert_eq!(parse("0").ok().and_then(|v| v.as_f64()), Some(0.0));
    assert_eq!(parse("95.25").ok().and_then(|v| v.as_f64()), Some(95.25));
}

#[test]
fn reads_strings_with_escapes() {
    assert_eq!(
        parse(r#""a\"b\\c\/d\n\t\r\b\f""#),
        Ok(text("a\"b\\c/d\n\t\r\u{8}\u{c}"))
    );
    assert_eq!(parse(r#""\u00e9\ud83d\ude00""#), Ok(text("é😀")));
    assert_eq!(parse("\"é😀\""), Ok(text("é😀")));
}

#[test]
fn reads_arrays_and_objects() {
    let value = parse(r#"{"a": [1, {"b": null}], "c": "d", "e": {}, "f": []}"#);
    let expected = Value::Object(vec![
        (
            "a".to_owned(),
            Value::Array(vec![
                Value::Number("1".to_owned()),
                Value::Object(vec![("b".to_owned(), Value::Null)]),
            ]),
        ),
        ("c".to_owned(), text("d")),
        ("e".to_owned(), Value::Object(Vec::new())),
        ("f".to_owned(), Value::Array(Vec::new())),
    ]);
    assert_eq!(value, Ok(expected));
}

#[test]
fn gives_access_to_fields() {
    let value = parse(r#"{"tool_input": {"command": "ls", "flags": [true]}}"#).unwrap();
    let input = value.get("tool_input").unwrap();
    assert_eq!(input.get("command").and_then(Value::as_str), Some("ls"));
    assert_eq!(input.get("missing"), None);
    let flags = input.get("flags").and_then(Value::as_array).unwrap();
    assert_eq!(flags[0].as_bool(), Some(true));
    assert_eq!(text("x").get("a"), None);
    assert_eq!(Value::Null.as_str(), None);
    assert_eq!(Value::Null.as_array(), None);
    assert_eq!(Value::Null.as_bool(), None);
    assert_eq!(Value::Null.as_f64(), None);
    assert_eq!(value.as_object().map(<[_]>::len), Some(1));
    assert_eq!(Value::Null.as_object(), None);
}

#[test]
fn reports_errors_with_their_offset() {
    assert_eq!(
        parse(""),
        Err(Error {
            offset: 0,
            message: "unexpected end"
        })
    );
    assert_eq!(parse("[1,]").map_err(|e| e.offset), Err(3));
    assert_eq!(parse("{\"a\" 1}").map_err(|e| e.offset), Err(5));
    assert_eq!(parse("tru").map_err(|e| e.offset), Err(0));
    assert_eq!(
        parse("1 2").map_err(|e| e.message),
        Err("text after the value")
    );
    assert_eq!(parse("\"a").map_err(|e| e.message), Err("unexpected end"));
    assert_eq!(parse("\"\\x\"").map_err(|e| e.message), Err("bad escape"));
    assert_eq!(
        parse("\"\\ud800\"").map_err(|e| e.message),
        Err("bad unicode escape")
    );
    assert_eq!(parse("-").map_err(|e| e.message), Err("bad number"));
    assert_eq!(
        parse("{1: 2}").map_err(|e| e.message),
        Err("expected a key")
    );
    assert_eq!(
        parse("[1 2]").map_err(|e| e.message),
        Err("expected a comma or a close")
    );
    assert_eq!(
        parse("\"\u{1}\"").map_err(|e| e.message),
        Err("control character in a string")
    );
}

#[test]
fn describes_an_error_with_its_offset() {
    let error = Error {
        offset: 7,
        message: "bad number",
    };
    assert_eq!(error.describe(), "bad number at byte 7");
}
