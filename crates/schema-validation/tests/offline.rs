use serde_json::json;
use zixcel_schema_validation::{OfflineValidator, parse_object};

#[test]
fn validates_explicit_registry_and_reports_safe_paths() {
    let uri = "https://schemas.example.invalid/text";
    let schema = json!({"type":"object","properties":{"a/b":{"$ref":uri}}});
    let trusted = json!({"$id":uri,"type":"string"});
    let validator = OfflineValidator::compile(&schema, [(uri.to_owned(), trusted)]).unwrap();
    assert!(validator.violations(&json!({"a/b":"ok"})).is_empty());
    let errors = validator.violations(&json!({"a/b":["irrelevant-value"]}));
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].instance_pointer, "/a~1b");
    assert!(!format!("{errors:?}").contains("irrelevant-value"));
}

#[test]
fn missing_external_references_are_never_fetched() {
    for uri in [
        "https://schemas.example.invalid/unregistered",
        "file:///etc/not-an-allowed-schema.json",
    ] {
        let direct = json!({"$ref":uri});
        assert!(OfflineValidator::compile(&direct, []).is_err());
        let root_uri = "urn:zixcel:trusted";
        assert!(
            OfflineValidator::compile(&json!({"$ref":root_uri}), [(root_uri.to_owned(), direct)])
                .is_err()
        );
    }
}

#[test]
fn parser_rejects_nested_duplicates_and_respects_the_budget() {
    for source in [
        r#"{"a":1,"\u0061":2}"#,
        r#"{"items":[{"b":1,"b":2}]}"#,
        r#"[{"a":1}]"#,
        r#"{"a":1} true"#,
    ] {
        assert!(parse_object(source.as_bytes(), 1024).is_err());
    }
    assert!(parse_object(b"{}", 1).is_err());
    assert!(parse_object(b"{}", 2).is_ok());
    let input = format!("{{\"a\":{}0{}}}", "[".repeat(66), "]".repeat(66));
    assert!(parse_object(input.as_bytes(), 4096).is_err());
    let marker = br#"{"$serde_json::private::Number":"user-controlled","x":18446744073709551616}"#;
    assert_eq!(
        parse_object(marker, 1024).unwrap()["x"].to_string(),
        "18446744073709551616"
    );
}

#[test]
fn validates_standard_formats() {
    let validator = OfflineValidator::compile(&json!({"format":"date-time"}), []).unwrap();
    assert!(
        validator
            .violations(&json!("2026-12-08T00:00:00Z"))
            .is_empty()
    );
    assert!(
        !validator
            .violations(&json!("2026-02-31T00:00:00Z"))
            .is_empty()
    );
}
