#![allow(clippy::unwrap_used)]
use super::*;

fn run(text: &str) -> String {
    step_input(text.parse().unwrap()).to_string()
}

const FIELD: &str = "pub run_cxt : Option < :: hf_core :: RunContext >";
const DOC: &str = "Only set when the step runs as part of a plan.";

#[test]
fn run_cxt_is_appended_last_with_its_doc_line() {
    let out = run("pub struct In { pub a: u8, b: String }");
    let tail = format!("b : String , # [doc = \" {DOC}\"] {FIELD} , }}");
    assert!(out.contains(&tail), "{out}");
    assert!(out.starts_with("pub struct In {"), "{out}");
}

#[test]
fn a_trailing_comma_is_not_doubled() {
    let out = run("struct In { a: u8, }");
    assert!(!out.contains(", ,"), "{out}");
    assert!(out.contains("a : u8 , # [doc"), "{out}");
}

#[test]
fn a_struct_without_fields_gets_run_cxt_alone() {
    let out = run("struct In {}");
    assert!(
        out.contains(&format!("{{ # [doc = \" {DOC}\"] {FIELD} , }}")),
        "{out}"
    );
}

#[test]
fn attributes_and_generics_stay() {
    let out = run("#[derive(Debug)] struct In<T> where T: Clone { a: T }");
    assert!(
        out.starts_with("# [derive (Debug)] struct In < T > where T : Clone {"),
        "{out}"
    );
    assert!(out.contains(FIELD), "{out}");
}

#[test]
fn an_existing_run_cxt_is_a_compile_error_naming_struct_and_field() {
    let out = run("struct In { run_cxt: u8 }");
    assert!(out.contains("compile_error"), "{out}");
    assert!(out.contains("In") && out.contains("run_cxt"), "{out}");
}

#[test]
fn tuple_unit_and_enum_are_compile_errors_naming_the_item() {
    for (src, name) in [
        ("struct T(u8);", "T"),
        ("struct U;", "U"),
        ("enum E { A }", "E"),
    ] {
        let out = run(src);
        assert!(out.contains("compile_error"), "{src}: {out}");
        assert!(out.contains(name), "{src}: {out}");
    }
}
