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
fn the_chain_wraps_the_parameters_adds_the_doc_and_the_pmcp_tool() {
    let item = tokens("/// doc\npub fn f(a: u8) -> u8 { a }");
    let args = parse(tokens("safety(idempotent = true)"), true).unwrap();
    let out = step_tool::step_tool(&args, item).to_string();
    assert!(
        out.starts_with(
            "# [:: pmcp :: mcp_tool (annotations (read_only = true , idempotent = true))]"
        ),
        "{out}"
    );
    for part in [
        "# [doc = ",
        ":: hf_core :: OrExpr < u8 >",
        "run_cxt",
        "pub fn f",
    ] {
        assert!(out.contains(part), "{part} in {out}");
    }
    assert_eq!(
        tag(tokens(""), tokens("fn f() {}"), true).to_string(),
        step_tool::step_tool(&parse(tokens(""), true).unwrap(), tokens("fn f() {}")).to_string()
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
