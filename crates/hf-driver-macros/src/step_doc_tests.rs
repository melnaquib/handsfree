#![allow(clippy::unwrap_used)]
use super::*;
use crate::parse;

fn run(attr: &str, item: &str) -> String {
    let args = parse(attr.parse().unwrap(), true).unwrap();
    step_doc(&args, item.parse().unwrap()).to_string()
}

#[test]
fn notes_is_always_there_after_the_step_doc_even_with_no_lines() {
    let out = run("", "# [doc = \" Mine.\"] pub fn f () { }");
    let (mine, notes) = (out.find("Mine.").unwrap(), out.find("# Notes").unwrap());
    assert!(
        out.starts_with("# [doc = \"Can be called directly"),
        "{out}"
    );
    assert!(mine < notes, "{out}");
    assert!(out.ends_with("pub fn f () { }"), "{out}");
    // A note starts its doc string: the constant paragraph also has "plan: {" inside.
    assert!(
        !out.contains("\"limits: {") && !out.contains("\"plan: {"),
        "{out}"
    );
}

#[test]
fn each_group_with_a_member_set_is_one_line_with_only_the_members_set() {
    let out = run(
        "limits(timeout_ms = 5000, cancellable = true), security(permission = \"input\"), \
         plan(human_ix = \"wait\", settle_delay_ms = 300, screenshot = \"after\")",
        "fn f() {}",
    );
    for line in [
        "limits: {timeout_ms: 5000, cancellable: true}",
        "security: {permission: \\\"input\\\"}",
        "plan: {settle_delay_ms: 300, screenshot: after, human_ix: wait}",
    ] {
        assert!(out.contains(line), "{line} in {out}");
    }
    assert!(
        !out.contains("max_result_bytes") && !out.contains("changes_ui"),
        "{out}"
    );
}

#[test]
fn an_empty_group_adds_nothing_and_safety_is_not_in_the_notes() {
    let out = run("limits(), safety(destructive = true)", "fn f() {}");
    assert!(
        !out.contains("limits:") && !out.contains("destructive"),
        "{out}"
    );
}

#[test]
fn both_docs_explain_overrides_scheme_and_kind_truthfully() {
    for (name, doc) in [("STEP_DOC", STEP_DOC), ("STEP_PLAN_DOC", STEP_PLAN_DOC)] {
        for needle in [
            "run_cxt.args_overrides",
            "argument name to Expr",
            "ignored until the middleware",
            "`xa11y_stable_id`",
            "`xa11y_selector`",
            "`cel` computes a value",
            "look an element up",
            "free string",
            "`element`, `window`, `string`, `bool`, `json`",
            "args_overrides}",
        ] {
            assert!(doc.contains(needle), "{name} lacks {needle}: {doc}");
        }
        assert!(!doc.contains("in the step call"), "{name}: {doc}");
        assert!(doc.contains("Only set when part of plan"), "{name}: {doc}");
    }
}
