//! `step_coord_args` changes the parameters: each `x: T` becomes `x: OrExpr<T>`, plus `run_cxt`.
use hf_core::{OrExpr, RunContext};
use hf_driver_macros::step_coord_args;

#[step_coord_args]
fn add(a: u32, b: u32) -> u32 {
    let (OrExpr::Val(a), OrExpr::Val(b)) = (a, b) else {
        return 0;
    };
    a + b
}

#[test]
fn the_parameters_are_wrapped_and_run_cxt_is_added() {
    let r: Option<RunContext> = None;
    assert_eq!(add(OrExpr::Val(1), OrExpr::Val(2), r), 3);
}
