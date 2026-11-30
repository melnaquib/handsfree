#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;

fn tokens(text: &str) -> Tokens {
    text.parse().unwrap()
}

#[test]
fn the_tag_sets_read_only() {
    let read = parse(tokens(""), true).unwrap();
    assert_eq!(read.safety.unwrap().read_only, Some(true));
    let act = parse(tokens("safety(destructive = false)"), false).unwrap();
    let safety = act.safety.unwrap();
    assert_eq!(
        (safety.read_only, safety.destructive),
        (Some(false), Some(false))
    );
}

#[test]
fn writing_read_only_is_an_error_and_the_item_stays_after_the_errors() {
    assert!(parse(tokens("safety(read_only = true)"), true).is_err());
    let out = tag(
        tokens("safety(read_only = true)"),
        tokens("fn f() {}"),
        true,
    )
    .to_string();
    assert!(
        out.contains("compile_error") && out.ends_with("fn f () { }"),
        "{out}"
    );
}

#[test]
fn the_chain_puts_the_doc_paragraph_in_front_and_keeps_the_item() {
    let item = tokens("/// doc\npub fn f(a: u8) -> u8 { a }");
    let args = parse(tokens("plan(settle_delay_ms = 1)"), false).unwrap();
    let out = chain(&args, item.clone()).to_string();
    assert!(out.starts_with("# [doc = "));
    assert!(out.ends_with(&item.to_string()));
    assert_eq!(
        tag(tokens(""), item.clone(), true).to_string(),
        chain(&parse(tokens(""), true).unwrap(), item).to_string()
    );
}

#[test]
fn a_chained_macro_alone_parses_the_same_arguments() {
    let item = tokens("fn f() {}");
    let ok = alone(tokens("plan(settle_delay_ms = 1)"), item.clone(), |_, i| i);
    assert_eq!(ok.to_string(), item.to_string());
    let bad = alone(tokens("nope = 1"), item, |_, i| i).to_string();
    assert!(bad.contains("compile_error"));
}
