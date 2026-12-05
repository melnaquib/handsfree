#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;

#[test]
fn the_three_members_round_trip() {
    let json = r#"{"scheme":"xa11y_stable_id","kind":"element","body":"abc"}"#;
    let e: Expr = serde_json::from_str(json).unwrap();
    assert_eq!(e.scheme, "xa11y_stable_id");
    assert_eq!(e.kind, "element");
    assert_eq!(e.body, "abc");
}

#[test]
fn a_member_left_out_or_an_unknown_one_is_an_error() {
    assert!(serde_json::from_str::<Expr>(r#"{"body":"abc"}"#).is_err());
    let extra = r#"{"scheme":"cel","kind":"string","body":"1","more":1}"#;
    assert!(serde_json::from_str::<Expr>(extra).is_err());
}

#[test]
fn the_kinds_json_and_bool_deserialize() {
    for kind in ["json", "bool"] {
        let json = format!(r#"{{"scheme":"cel","kind":"{kind}","body":"true"}}"#);
        let e: Expr = serde_json::from_str(&json).unwrap();
        assert_eq!(e.kind, kind);
    }
}
