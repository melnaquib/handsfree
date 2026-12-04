#![allow(clippy::unwrap_used)]
use super::*;

fn tokens(text: &str) -> TokenStream {
    text.parse().unwrap()
}

#[test]
fn the_block_gets_mcp_server_and_a_tagged_method_gets_mcp_tool() {
    let out = driver(
        tokens(""),
        tokens("impl A { #[step_read] pub fn f(&self, i: In) -> Out { todo!() } fn g(&self) {} }"),
    )
    .to_string();
    assert!(out.starts_with("# [:: pmcp :: mcp_server] impl A"), "{out}");
    assert!(
        out.contains("# [mcp_tool (annotations (read_only = true))]"),
        "{out}"
    );
    assert!(!out.contains("step_read"), "{out}");
    assert!(out.contains("fn g (& self) { }"), "{out}");
}

#[test]
fn a_prefix_names_the_tools_and_defines_driver_prefix() {
    let out = driver(
        tokens("prefix = \"a11y\""),
        tokens("impl A { #[step_act(safety(destructive = true))] pub fn click(&self) {} }"),
    )
    .to_string();
    assert!(out.contains("macro_rules ! driver_prefix"), "{out}");
    assert!(out.contains("name = \"a11y_click\""), "{out}");
    assert!(out.contains("destructive = true"), "{out}");
    assert!(out.contains("read_only = false"), "{out}");
}

#[test]
fn a_bad_argument_is_a_compile_error_and_the_block_stays() {
    let out = driver(tokens("nope = 1"), tokens("impl A {}")).to_string();
    assert!(
        out.contains("compile_error") && out.ends_with("impl A { }"),
        "{out}"
    );
    let out = driver(
        tokens(""),
        tokens("impl A { #[step_read(nope = 1)] fn f(&self) {} }"),
    )
    .to_string();
    assert!(out.contains("compile_error"), "{out}");
}
