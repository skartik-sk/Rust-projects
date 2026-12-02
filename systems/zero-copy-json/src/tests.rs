use crate::*;

#[test]
fn parses_literals_arrays_objects_and_borrowed_scalar_slices() {
    let input = br#"{"ok":true,"items":[null,false,-12.50e+2],"name":"alice"}"#;
    let value = parse_json(input).unwrap();

    let JsonValue::Object(members) = value else {
        panic!("expected object");
    };
    assert_eq!(members[0].key, "ok");
    assert_eq!(members[1].key, "items");
    assert_eq!(members[2].key, "name");
    assert_eq!(members[2].value, JsonValue::String("alice"));

    let JsonValue::Array(items) = &members[1].value else {
        panic!("expected array");
    };
    assert_eq!(items[0], JsonValue::Null);
    assert_eq!(items[1], JsonValue::Bool(false));
    assert_eq!(items[2], JsonValue::Number("-12.50e+2"));
}

#[test]
fn lints_duplicate_keys_and_depth_limit() {
    let value = parse_json(br#"{"a":1,"nested":{"a":2},"a":3}"#).unwrap();
    let duplicates = lint_duplicate_keys(&value);
    assert_eq!(duplicates.len(), 1);
    assert_eq!(duplicates[0].path, "$");
    assert_eq!(duplicates[0].key, "a");

    let err = Parser::new(br#"[[[["x"]]]]"#)
        .with_depth_limit(3)
        .parse()
        .unwrap_err();
    assert_eq!(err.kind, JsonErrorKind::DepthLimitExceeded);
}

#[test]
fn reports_line_column_for_invalid_numbers_and_strings() {
    let number_err = parse_json(b"{\n  \"n\": 01\n}").unwrap_err();
    assert_eq!(number_err.kind, JsonErrorKind::InvalidNumber);
    assert_eq!(number_err.line, 2);
    assert_eq!(number_err.column, 9);

    let string_err = parse_json(br#"{"s":"bad\q"}"#).unwrap_err();
    assert_eq!(string_err.kind, JsonErrorKind::InvalidEscape);
    assert_eq!(string_err.line, 1);
    assert_eq!(string_err.column, 11);
}
