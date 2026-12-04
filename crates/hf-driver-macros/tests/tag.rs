//! The tags turn a function that takes one input struct into a pmcp tool, with and without
//! arguments. pmcp's `mcp_tool` replaces the function with a constructor of the tool.
use hf_driver_macros::{step_act, step_read};
use pmcp::ToolHandler;
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
struct In {
    n: u8,
}

#[step_read]
/// Plain.
fn plain(input: In) -> pmcp::Result<u8> {
    Ok(input.n)
}

#[step_read(safety(idempotent = true), plan(changes_ui = false))]
/// Documented.
fn with_args(input: In) -> pmcp::Result<u8> {
    Ok(input.n)
}

#[step_act(
    safety(destructive = false),
    plan(settle_delay_ms = 300, screenshot = "after")
)]
/// Acts.
fn act(input: In) -> pmcp::Result<u8> {
    Ok(input.n)
}

#[test]
fn the_tags_make_tools_with_the_annotations_of_the_tag_and_its_arguments() {
    let hint = |t: &dyn ToolHandler| {
        let info = t.metadata().unwrap();
        let a = info.annotations.unwrap();
        (a.read_only_hint, a.destructive_hint, a.idempotent_hint)
    };
    assert_eq!(hint(&plain()), (Some(true), None, None));
    assert_eq!(hint(&with_args()), (Some(true), None, Some(true)));
    assert_eq!(hint(&act()), (Some(false), Some(false), None));
}
