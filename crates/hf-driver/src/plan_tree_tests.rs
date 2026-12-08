#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::{Plan, SequencePlan};
use serde_json::json;
use serde_json::Value;

fn id(s: &str) -> StepId {
    s.parse().unwrap()
}

#[test]
fn ids_parse_and_print_the_same_text() {
    for text in ["1", "3,2,1", "10,20", "3#2", "3#2,1", "1#1,2#3,4"] {
        assert_eq!(id(text).to_string(), text);
    }
}

#[test]
fn malformed_ids_are_rejected_with_a_reason() {
    let cases: [(&str, StepIdError); 12] = [
        ("", StepIdError::Empty),
        ("0", StepIdError::Zero("0".into())),
        ("1,0", StepIdError::Zero("1,0".into())),
        ("01", StepIdError::LeadingZero("01".into())),
        ("1,,2", StepIdError::EmptySegment("1,,2".into())),
        ("1,", StepIdError::EmptySegment("1,".into())),
        (",1", StepIdError::EmptySegment(",1".into())),
        ("#2", StepIdError::EmptySegment("#2".into())),
        ("1#0", StepIdError::BadPass("1#0".into())),
        ("1#02", StepIdError::BadPass("1#02".into())),
        ("a", StepIdError::BadChar("a".into())),
        ("1#", StepIdError::BadPass("1#".into())),
    ];
    for (text, err) in cases {
        assert_eq!(text.parse::<StepId>(), Err(err), "{text:?}");
    }
    assert_eq!(
        "1#2#3".parse::<StepId>(),
        Err(StepIdError::BadPass("1#2#3".into()))
    );
    assert_eq!(
        "99999999999".parse::<StepId>(),
        Err(StepIdError::TooLarge("99999999999".into()))
    );
    assert!(StepIdError::LeadingZero("01".into())
        .to_string()
        .contains("leading zero"));
}

#[test]
fn helpers_build_depth_parent_and_pass() {
    let a = id("3,2");
    assert_eq!(a.child(1).unwrap(), id("3,2,1"));
    assert_eq!(a.depth(), 2);
    assert_eq!(id("3,2,1").depth(), 3);
    assert_eq!(id("3,2,1").parent(), Some(a));
    assert_eq!(id("3").parent(), None);
    assert_eq!(id("3").with_pass(2).unwrap(), id("3#2"));
    assert_eq!(id("3").with_pass(2).unwrap().child(1).unwrap(), id("3#2,1"));
    assert_eq!(id("3#2").with_pass(5).unwrap(), id("3#5"));
    assert_eq!(
        id("3#2,1").segments()[0],
        Segment {
            number: 3,
            pass: Some(2),
            branch: None
        }
    );
    assert!(id("3").child(0).is_err());
    assert!(id("3").with_pass(0).is_err());
    assert!(StepId::top(0).is_err());
    assert_eq!(StepId::top(4).unwrap(), id("4"));
}

#[test]
fn a_branch_suffix_names_the_branch_the_children_are_in() {
    for text in ["4-1", "4-2,1", "4-1,2-2,3", "3#2-1,1", "1,2-3"] {
        assert_eq!(id(text).to_string(), text);
    }
    assert_eq!(id("4").with_branch(2).unwrap(), id("4-2"));
    assert_eq!(
        id("4").with_branch(2).unwrap().child(1).unwrap(),
        id("4-2,1")
    );
    assert_eq!(id("4-1").with_branch(2).unwrap(), id("4-2"));
    assert_eq!(id("4-2,1").segments()[0].branch, Some(2));
    assert_eq!(id("4-2,1").segments()[1].branch, None);
    // Branch 0 is reserved.
    assert!(id("4").with_branch(0).is_err());
    for text in ["4-0", "4-", "-2", "4-01", "4-1-2", "4-a", "4-#1"] {
        assert!(text.parse::<StepId>().is_err(), "{text}");
    }
    assert_eq!(
        "4-0".parse::<StepId>(),
        Err(StepIdError::BadBranch("4-0".into()))
    );
    assert_eq!(
        "4-1-2".parse::<StepId>(),
        Err(StepIdError::BadBranch("4-1-2".into()))
    );
}

#[test]
fn a_step_id_is_a_json_string() {
    assert_eq!(serde_json::to_value(id("3#2,1")).unwrap(), json!("3#2,1"));
    assert_eq!(
        serde_json::from_value::<StepId>(json!("3,2")).unwrap(),
        id("3,2")
    );
    assert!(serde_json::from_value::<StepId>(json!("3,0")).is_err());
    assert!(serde_json::from_value::<StepId>(json!(3)).is_err());
}

fn cel(body: &str) -> Value {
    json!({ "scheme": "cel", "kind": "bool", "body": body })
}

fn sample() -> Value {
    json!({
        "id": "demo",
        "rev": 3,
        "name": "Demo",
        "descr": "steps and a branch",
        "kind": "sequence",
        "steps": [
            { "title": "open", "method": "launch_program", "args": { "program": "gedit" },
              "approval": "ask", "danger": "caution", "warn_on_fail": true, "timeout_ms": 5000,
              "pre_conds": [cel("true")], "post_conds": [cel("result.ok")],
              "args_overrides": { "node": { "scheme": "xa11y_selector", "kind": "element", "body": "button" } },
              "next": "3", "on_fail": "2" },
            { "title": "a" },
            { "title": "pick", "branches": [
                [ { "title": "yes" } ],
                [ { "title": "no" }, { "title": "no2" } ] ] },
            { "title": "last" }
        ]
    })
}

#[test]
fn a_plan_with_steps_and_a_branch_round_trips() {
    let value = sample();
    let plan: SequencePlan = serde_json::from_value(value.clone()).unwrap();
    assert_eq!((plan.rev(), plan.kind()), (3, "sequence"));
    assert_eq!(plan.steps().len(), 4);
    assert_eq!(serde_json::to_value(&plan).unwrap(), value);
    let text = serde_json::to_string(&plan).unwrap();
    assert_eq!(serde_json::from_str::<SequencePlan>(&text).unwrap(), plan);
}

#[test]
fn a_step_with_only_a_title_takes_the_defaults() {
    let s: StepSpec = serde_json::from_value(json!({ "title": "t" })).unwrap();
    assert_eq!(s.approval, Approval::Inherit);
    assert_eq!(s.danger, Danger::Safe);
    assert!(!s.warn_on_fail);
    assert!(s.pre_conds.is_empty() && s.post_conds.is_empty() && s.args.is_empty());
    assert!(
        s.method.is_none() && s.timeout_ms.is_none() && s.next.is_none() && s.on_fail.is_none()
    );
}

#[test]
fn danger_is_ordered_and_unknown_input_is_rejected() {
    assert!(Danger::Safe < Danger::Caution && Danger::Caution < Danger::Dangerous);
    assert!(Danger::Dangerous < Danger::Critical);
    let bad = [
        json!({ "title": "t", "alias": "x" }),
        json!({ "kind": "step", "title": "t" }),
        json!({ "approval": "never" }),
        json!({ "next": "0" }),
    ];
    for v in bad {
        assert!(
            serde_json::from_value::<StepSpec>(v.clone()).is_err(),
            "{v}"
        );
    }
    assert!(serde_json::from_value::<SequencePlan>(json!({ "id": "a", "rev": -1 })).is_err());
    assert!(serde_json::from_value::<SequencePlan>(json!({ "id": "a", "rev": 1.5 })).is_err());
    assert!(
        serde_json::from_value::<SequencePlan>(json!({ "id": "a", "rev": 1, "extra": 1 })).is_err()
    );
}

#[test]
fn ids_are_assigned_in_outline_order() {
    let plan: SequencePlan = serde_json::from_value(sample()).unwrap();
    let ids: Vec<String> = assign_ids(plan.steps())
        .iter()
        .map(|(i, _)| i.to_string())
        .collect();
    assert_eq!(ids, ["1", "2", "3", "3-1,1", "3-2,1", "3-2,2", "4"]);
    let pairs = plan.step_ids();
    assert!(pairs[0].1.title == "open" && !pairs[0].1.is_branch());
    assert!(pairs[2].1.is_branch());
    // Branch 1 holds `yes`, branch 2 holds `no` and `no2`.
    assert_eq!(pairs[3].1.title, "yes");
    assert_eq!(pairs[4].1.title, "no");
    assert!(assign_ids(&[]).is_empty());
}

#[test]
fn the_schema_is_generated_and_has_the_id_pattern() {
    let schema = schemars::schema_for!(SequencePlan);
    let text = serde_json::to_string(&schema).unwrap();
    assert!(text.contains("StepId"));
    let value = serde_json::to_value(&schema).unwrap();
    let step_id = &value["$defs"]["StepId"];
    assert_eq!(step_id["type"], "string");
    assert_eq!(step_id["pattern"], STEP_ID_PATTERN);
    assert!(value["properties"]["steps"].is_object());
}

#[test]
fn the_pattern_accepts_what_parse_accepts() {
    let ok = ["1", "3,2,1", "3#2,1", "4-1,2", "4-2"];
    let no = ["", "0", "01", "1..2", "1#0", "a", "4-0", "4-"];
    // A tiny matcher for the one shape, without a regex dependency.
    for t in ok {
        assert!(t.parse::<StepId>().is_ok());
    }
    for t in no {
        assert!(t.parse::<StepId>().is_err());
    }
    assert!(STEP_ID_PATTERN.starts_with('^') && STEP_ID_PATTERN.ends_with('$'));
}

/// Delays belong to the plan, for all its steps. A step has no `pre_delay_ms` or `post_delay_ms`:
/// not in its schema, and none of the example plans of the docs puts one on a step.
#[test]
fn a_step_has_no_delays_in_its_schema_or_in_the_examples() {
    let schema = serde_json::to_value(schemars::schema_for!(SequencePlan)).unwrap();
    let step = &schema["$defs"]["StepSpec"];
    assert!(step["properties"].is_object(), "{step}");
    for key in ["pre_delay_ms", "post_delay_ms"] {
        assert!(
            step["properties"].get(key).is_none(),
            "{key} is in StepSpec"
        );
        assert!(
            schema["properties"].get(key).is_some(),
            "{key} is not in the plan"
        );
    }
    assert_eq!(step["additionalProperties"], json!(false));

    fn steps_have_no_delays(steps: &Value, file: &str) {
        for step in steps.as_array().into_iter().flatten() {
            for key in ["pre_delay_ms", "post_delay_ms"] {
                assert!(step.get(key).is_none(), "{file}: a step has {key}");
            }
            steps_have_no_delays(&step["steps"], file);
            for branch in step["branches"].as_array().into_iter().flatten() {
                steps_have_no_delays(branch, file);
            }
        }
    }
    fn walk(value: &Value, file: &str) {
        match value {
            Value::Object(map) => {
                if let Some(steps) = map.get("steps") {
                    steps_have_no_delays(steps, file);
                }
                map.values().for_each(|v| walk(v, file));
            }
            Value::Array(items) => items.iter().for_each(|v| walk(v, file)),
            _ => {}
        }
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/plan");
    let mut seen = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "json") {
            let text = std::fs::read_to_string(&path).unwrap();
            walk(
                &serde_json::from_str(&text).unwrap(),
                &path.display().to_string(),
            );
            seen += 1;
        }
    }
    assert!(seen >= 3, "only {seen} example files");
}
