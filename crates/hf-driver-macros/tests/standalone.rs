//! The three chained macros also work on their own.
use hf_driver_macros::{step_doc, step_params_expr, step_run_cxt};

#[step_params_expr]
#[step_run_cxt(plan(settle_delay_ms = 1))]
#[step_doc]
fn f() -> u8 {
    7
}

#[test]
fn a_function_with_the_standalone_macros_still_runs() {
    assert_eq!(f(), 7);
}
