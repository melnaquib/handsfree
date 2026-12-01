//! `tool_args` changes the parameters: each `x: T` becomes `x: OrExpr<T>`, plus `run_cxt`.
use hf_driver_macros::tool_args;

struct OrExpr<T>(T);
struct RunContext;

#[tool_args]
fn add(a: u32, b: u32) -> u32 {
    let (OrExpr(a), OrExpr(b)) = (a, b);
    a + b
}

#[test]
fn the_parameters_are_wrapped_and_run_cxt_is_added() {
    let r: Option<RunContext> = None;
    assert_eq!(add(OrExpr(1), OrExpr(2), r), 3);
}
