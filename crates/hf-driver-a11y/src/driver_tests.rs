#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;

#[test]
fn the_steps_register_without_conflicts() {
    let caps = build_ops().unwrap_or_else(|e| panic!("{e}")).caps();
    assert_eq!(caps.read_ops, ["node_info", "tree", "window_info"]);
    assert_eq!(
        caps.act_ops,
        [
            "click",
            "close_window",
            "focus",
            "invoke",
            "launch",
            "open",
            "set_value",
            "type_text"
        ]
    );
}
