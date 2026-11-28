use rf_json_parser::{Error, parse};
use serde_json::json;

#[test]
fn merged_configuration() {
    assert_eq!(
        parse(include_str!("../fixtures/config.json")),
        Ok(json!({"workers": 7, "flags": [true, null]}))
    );
}

#[test]
fn import_record_boundary() {
    assert_eq!(parse(r#"{"workers": 3} []"#), Err(Error::TrailingInput));
}

#[test]
fn nesting_and_syntax() {
    assert_eq!(
        parse(" [null, -1.25e2, {}, []] \r\n"),
        Ok(json!([null, -125.0, {}, []]))
    );
    assert_eq!(parse("[1,]"), Err(Error::Syntax));
    let input = format!("{}0{}", "[".repeat(33), "]".repeat(33));
    assert_eq!(parse(&input), Err(Error::TooDeep));
}
