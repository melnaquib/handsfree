#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;

const BASE: &str = r#""driver_id":"d","plan_id":"p","run_id":"r","step_id":"s""#;

fn parse(extra: &str) -> Result<RunContext, serde_json::Error> {
    serde_json::from_str(&format!("{{{BASE}{extra}}}"))
}

#[test]
fn args_overrides_left_out_is_none() {
    assert_eq!(parse("").unwrap().args_overrides, None);
}

#[test]
fn an_empty_map_parses() {
    let c = parse(r#","args_overrides":{}"#).unwrap();
    assert_eq!(c.args_overrides, Some(std::collections::BTreeMap::new()));
}

#[test]
fn a_map_with_an_expr_keeps_key_order() {
    let e = r#"{"scheme":"cel","kind":"json","body":"1"}"#;
    let c = parse(&format!(r#","args_overrides":{{"b":{e},"a":{e}}}"#)).unwrap();
    let m = c.args_overrides.unwrap();
    assert_eq!(m.keys().collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!(m["a"].scheme, "cel");
}

#[test]
fn an_entry_with_a_member_left_out_or_extra_is_an_error() {
    let missing = r#","args_overrides":{"a":{"scheme":"cel","kind":"json"}}"#;
    assert!(parse(missing).is_err());
    let extra = r#","args_overrides":{"a":{"scheme":"cel","kind":"json","body":"1","x":1}}"#;
    assert!(parse(extra).is_err());
}

#[test]
fn the_four_required_fields_are_still_required() {
    for field in ["driver_id", "plan_id", "run_id", "step_id"] {
        let mut v: serde_json::Value = serde_json::from_str(&format!("{{{BASE}}}")).unwrap();
        v.as_object_mut().unwrap().remove(field);
        assert!(serde_json::from_value::<RunContext>(v).is_err(), "{field}");
    }
}

#[test]
fn the_schema_has_an_optional_bare_args_overrides_and_no_expr_copy() {
    // The full Expr schema was copied into every step tool's input schema, for a feature nothing
    // reads yet: the property is a bare object, and the value is still parsed as Exprs.
    let schema = serde_json::to_value(schemars::schema_for!(RunContext)).unwrap();
    let required = schema["required"].as_array().unwrap();
    assert!(!required.iter().any(|r| r == "args_overrides"));
    let prop = &schema["properties"]["args_overrides"];
    assert_eq!(
        prop["type"],
        serde_json::json!(["object", "null"]),
        "{prop}"
    );
    assert!(!schema.to_string().contains("\"scheme\""), "{schema}");
    assert!(
        schema.to_string().len() < 900,
        "{} chars",
        schema.to_string().len()
    );
}
