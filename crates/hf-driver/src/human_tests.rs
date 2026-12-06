use super::*;

#[test]
fn the_plan_text_lists_step_names_only() {
    let calls = [
        Call {
            step: "focus".into(),
            target: Some("w1".into()),
            args: serde_json::json!({ "x": "hunter2" }),
        },
        Call {
            step: "type_text".into(),
            target: None,
            args: serde_json::Value::Null,
        },
    ];
    let text = plan_text(&calls);
    assert_eq!(text, "Run these 2 steps in order?\n1. focus\n2. type_text");
    assert!(!text.contains("hunter2") && !text.contains("w1"));
}

#[test]
fn one_step_is_not_plural() {
    let calls = [Call {
        step: "click".into(),
        target: None,
        args: serde_json::Value::Null,
    }];
    assert_eq!(plan_text(&calls), "Run this step?\n1. click");
}
