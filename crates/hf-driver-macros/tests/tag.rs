//! The tags leave the function as it is, with and without arguments.
use hf_driver_macros::{step_act, step_read};

#[step_read]
fn plain() -> u8 {
    1
}

#[step_read(safety(idempotent = true), plan(changes_ui = false))]
/// Documented.
fn with_args() -> u8 {
    2
}

#[step_act(
    safety(destructive = false),
    plan(settle_delay_ms = 300, screenshot = "after")
)]
fn act() -> u8 {
    3
}

#[test]
fn tagged_functions_still_run() {
    assert_eq!((plain(), with_args(), act()), (1, 2, 3));
}
