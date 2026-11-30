#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;

#[test]
fn a_plain_value_is_a_val() {
    let p: OrExpr<u32> = serde_json::from_str("300").unwrap();
    assert_eq!(p, OrExpr::Val(300));
}

#[test]
fn a_string_value_is_a_val() {
    let p: OrExpr<String> = serde_json::from_str(r#""abc""#).unwrap();
    assert_eq!(p, OrExpr::Val("abc".to_string()));
}

#[test]
fn an_object_with_the_three_members_is_an_expr() {
    let p: OrExpr<u32> =
        serde_json::from_str(r#"{"scheme":"cel","kind":"u32","body":"1 + 1"}"#).unwrap();
    assert_eq!(
        p,
        OrExpr::Expr(Expr {
            scheme: "cel".into(),
            kind: "u32".into(),
            body: "1 + 1".into()
        })
    );
}

#[test]
fn neither_a_value_nor_a_full_expr_is_an_error() {
    assert!(serde_json::from_str::<OrExpr<u32>>(r#"{"body":"1"}"#).is_err());
    assert!(serde_json::from_str::<OrExpr<u32>>(r#""abc""#).is_err());
}

#[test]
fn the_schema_offers_both_forms() {
    let schema = serde_json::to_string(&schemars::schema_for!(OrExpr<u32>)).unwrap();
    assert!(schema.contains("anyOf") && schema.contains("scheme"));
}
