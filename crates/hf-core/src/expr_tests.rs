#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;

#[test]
fn members_left_out_are_none() {
    let e: Expr = serde_json::from_str(r#"{"body": "abc"}"#).unwrap();
    assert_eq!(e, Expr::new("abc"));
    assert_eq!("abc".parse::<Expr>().unwrap(), e);
}

#[test]
fn the_full_form_round_trips() {
    let json = r#"{"scheme":"xa11y_stable_id","type":"element","body":"abc"}"#;
    let e: Expr = serde_json::from_str(json).unwrap();
    assert_eq!(e.scheme.as_deref(), Some("xa11y_stable_id"));
    assert_eq!(e.res_type.as_deref(), Some("element"));
    assert_eq!(serde_json::to_string(&e).unwrap(), json);
}

#[test]
fn a_body_is_required() {
    assert!(serde_json::from_str::<Expr>(r#"{"scheme": "cel"}"#).is_err());
}
