//! The planner and runner servers: tool names and schemas, the checks, and what the a11y driver
//! holds afterwards. The plans here have no steps: `do_run` waits for a step's tool call, so a plan with
//! a step would not finish.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use hf_handeye_core::build_handeye_server;
use pmcp::types::ToolInfo;
use pmcp::RequestHandlerExtra;
use pmcp::Server;
use serde_json::{json, Value};

fn info(name: &str) -> ToolInfo {
    let server = build_handeye_server().unwrap();
    server
        .get_tool(name)
        .unwrap_or_else(|| panic!("tool {name} missing"))
        .metadata()
        .unwrap_or_else(|| panic!("tool {name} has no metadata"))
}

async fn call(name: &str, args: Value) -> String {
    err_on(&build_handeye_server().unwrap(), name, args).await
}

/// The error text of a call that must fail, on a server whose driver state is kept between calls.
async fn err_on(server: &Server, name: &str, args: Value) -> String {
    let tool = server.get_tool(name).expect("tool");
    match tool.handle(args, RequestHandlerExtra::default()).await {
        Ok(v) => panic!("expected an error, got {v}"),
        Err(e) => e.to_string(),
    }
}

/// The answer of a call that must succeed.
async fn ok_on(server: &Server, name: &str, args: Value) -> Value {
    let tool = server.get_tool(name).expect("tool");
    tool.handle(args, RequestHandlerExtra::default())
        .await
        .unwrap_or_else(|e| panic!("{name} failed: {e}"))
}

fn plan_rev(id: &str, rev: u64) -> Value {
    json!({"id": id, "rev": rev, "steps": []})
}

fn plan() -> Value {
    json!({"id": "p", "rev": 1, "steps": []})
}

fn props(name: &str) -> Value {
    info(name).input_schema["properties"].clone()
}

fn required(name: &str) -> Vec<String> {
    info(name).input_schema["required"]
        .as_array()
        .map(|a| a.iter().map(|v| v.as_str().unwrap().to_string()).collect())
        .unwrap_or_default()
}

#[test]
#[ignore = "the plan and run tools are disabled while handsfree is developed; plan_and_run is tested below"]
fn the_descriptions_come_from_the_rustdoc() {
    for (name, text) in [
        ("plan", "answers its `plan_id` and `rev`"),
        ("run", "latest rev unless `rev` is given"),
        ("plan_and_run", "answers `plan_id`, `rev` and `run_id`"),
    ] {
        let description = info(name).description.unwrap_or_default();
        // The wording differs from the old `description = ...` arguments, so this shows pmcp read the doc.
        assert!(
            description.contains(text)
                || description.contains(&text.replace("latest", "the latest")),
            "{name}: {description}"
        );
    }
}

#[test]
#[ignore = "the plan and run tools are disabled while handsfree is developed; plan_and_run is tested below"]
fn the_tools_are_listed_with_their_schemas() {
    let p = props("plan");
    assert!(p.get("driver").is_some() && p.get("plan").is_some());
    // The SequencePlan schema is in the input, inline or by reference.
    let schema = info("plan").input_schema.to_string();
    assert!(schema.contains("warn_on_fail"), "{schema}");
    assert!(schema.contains("steps"), "{schema}");
    assert_eq!(required("plan"), ["driver", "plan"]);

    let r = props("run");
    for k in ["driver", "plan_id", "rev", "waiton", "prerun"] {
        assert!(r.get(k).is_some(), "{k}");
    }
    let req = required("run");
    assert!(req.contains(&"driver".into()) && req.contains(&"plan_id".into()));
    for k in ["rev", "waiton", "prerun"] {
        assert!(!req.contains(&k.to_string()), "{k} must be optional");
    }

    let rp = props("plan_and_run");
    assert!(rp.get("plan").is_some() && rp.get("run").is_some());
    assert_eq!(required("plan_and_run"), ["plan"]);
    let schema = info("plan_and_run").input_schema.to_string();
    for k in [
        "driver",
        "plan_id",
        "rev",
        "waiton",
        "prerun",
        "warn_on_fail",
    ] {
        assert!(schema.contains(k), "{k}");
    }
}

#[test]
fn the_old_name_is_gone() {
    let server = build_handeye_server().unwrap();
    assert!(server.get_tool("run_and_plan").is_none());
}

#[tokio::test]
#[ignore = "the plan and run tools are disabled while handsfree is developed; plan_and_run is tested below"]
async fn an_unknown_driver_is_an_error() {
    for (tool, args) in [
        ("plan", json!({"driver": "nope", "plan": plan()})),
        ("run", json!({"driver": "nope", "plan_id": "p"})),
        (
            "plan_and_run",
            json!({"plan": {"driver": "nope", "plan": plan()}}),
        ),
    ] {
        let e = call(tool, args).await;
        assert!(e.contains("unknown driver `nope`"), "{tool}: {e}");
    }
}

#[tokio::test]
#[ignore = "the plan and run tools are disabled while handsfree is developed; plan_and_run is tested below"]
async fn an_invalid_plan_names_the_problem() {
    let empty_id = json!({"id": "", "rev": 1});
    let e = call("plan", json!({"driver": "a11y", "plan": empty_id})).await;
    assert!(e.contains("`id` is empty"), "{e}");

    let mut bad = plan();
    bad["warn_on_fail"] = json!(["7"]);
    let e = call(
        "plan_and_run",
        json!({"plan": {"driver": "a11y", "plan": bad}}),
    )
    .await;
    assert!(e.contains("warn_on_fail names step `7`"), "{e}");

    let mut bad = plan();
    bad["warn_on_fail"] = json!(["x"]);
    let e = call("plan", json!({"driver": "a11y", "plan": bad})).await;
    assert!(e.contains("not a step id"), "{e}");
}

#[tokio::test]
#[ignore = "the plan and run tools are disabled while handsfree is developed; plan_and_run is tested below"]
async fn plan_registers_and_the_same_id_and_rev_twice_is_an_error() {
    let server = build_handeye_server().unwrap();
    let args = json!({"driver": "a11y", "plan": plan_rev("p", 1)});
    let out = ok_on(&server, "plan", args.clone()).await;
    assert_eq!(out, json!({"plan_id": "p", "rev": 1}));
    let e = err_on(&server, "plan", args).await;
    assert!(e.contains("plan p revision 1 already exists"), "{e}");
}

#[tokio::test]
#[ignore = "the plan and run tools are disabled while handsfree is developed; plan_and_run is tested below"]
async fn a_new_rev_of_the_same_id_works() {
    let server = build_handeye_server().unwrap();
    for rev in [1, 2] {
        let args = json!({"driver": "a11y", "plan": plan_rev("p", rev)});
        let out = ok_on(&server, "plan", args).await;
        assert_eq!(out, json!({"plan_id": "p", "rev": rev}));
    }
    // `run` without a rev takes the latest.
    ok_on(&server, "run", json!({"driver": "a11y", "plan_id": "p"})).await;
    ok_on(
        &server,
        "run",
        json!({"driver": "a11y", "plan_id": "p", "rev": 1}),
    )
    .await;
    let e = err_on(
        &server,
        "run",
        json!({"driver": "a11y", "plan_id": "p", "rev": 3}),
    )
    .await;
    assert!(e.contains("unknown plan `p` revision 3"), "{e}");
}

#[tokio::test]
#[ignore = "the plan and run tools are disabled while handsfree is developed; plan_and_run is tested below"]
async fn run_of_an_unknown_plan_is_an_error() {
    let server = build_handeye_server().unwrap();
    let e = err_on(&server, "run", json!({"driver": "a11y", "plan_id": "zz"})).await;
    assert!(e.contains("unknown plan `zz`"), "{e}");
}

#[tokio::test]
#[ignore = "the plan and run tools are disabled while handsfree is developed; plan_and_run is tested below"]
async fn run_with_an_unknown_prerun_is_an_error_and_a_known_one_is_not() {
    let server = build_handeye_server().unwrap();
    ok_on(
        &server,
        "plan",
        json!({"driver": "a11y", "plan": plan_rev("p", 1)}),
    )
    .await;
    let e = err_on(
        &server,
        "run",
        json!({"driver": "a11y", "plan_id": "p", "prerun": "nope"}),
    )
    .await;
    assert!(e.contains("unknown prerun run `nope`"), "{e}");

    let first = ok_on(&server, "run", json!({"driver": "a11y", "plan_id": "p"})).await;
    let first = first["run_id"].as_str().unwrap().to_string();
    let second = ok_on(
        &server,
        "run",
        json!({"driver": "a11y", "plan_id": "p", "prerun": first, "waiton": "ready"}),
    )
    .await;
    assert_ne!(second["run_id"], json!(first));
}

#[tokio::test]
#[ignore = "the plan and run tools are disabled while handsfree is developed; plan_and_run is tested below"]
async fn plan_and_run_adds_both_to_the_driver() {
    let server = build_handeye_server().unwrap();
    let out = ok_on(
        &server,
        "plan_and_run",
        json!({"plan": {"driver": "a11y", "plan": plan_rev("p", 2)}}),
    )
    .await;
    assert_eq!(out["plan_id"], "p");
    assert_eq!(out["rev"], 2);
    let run_id = out["run_id"].as_str().unwrap().to_string();
    assert!(!run_id.is_empty());

    // The plan is in the driver: the same id and rev cannot be added again.
    let e = err_on(
        &server,
        "plan",
        json!({"driver": "a11y", "plan": plan_rev("p", 2)}),
    )
    .await;
    assert!(e.contains("already exists"), "{e}");
    // The run is in the driver: a later run may name it as its prerun.
    ok_on(
        &server,
        "run",
        json!({"driver": "a11y", "plan_id": "p", "prerun": run_id}),
    )
    .await;
}

#[tokio::test]
async fn plan_and_run_takes_repeated_fields_that_agree() {
    let server = build_handeye_server().unwrap();
    let out = ok_on(
        &server,
        "plan_and_run",
        json!({
            "plan": {"driver": "a11y", "plan": plan_rev("p", 1)},
            "run": {"driver": "a11y", "plan_id": "p", "rev": 1, "waiton": "w"}
        }),
    )
    .await;
    assert_eq!(out["rev"], 1);
}

#[tokio::test]
#[ignore = "the plan and run tools are disabled while handsfree is developed; plan_and_run is tested below"]
async fn plan_and_run_with_a_mismatch_names_the_field() {
    let server = build_handeye_server().unwrap();
    for (run, field) in [
        (json!({"driver": "other"}), "run.driver"),
        (json!({"plan_id": "q"}), "run.plan_id"),
        (json!({"rev": 2}), "run.rev"),
    ] {
        let e = err_on(
            &server,
            "plan_and_run",
            json!({"plan": {"driver": "a11y", "plan": plan_rev("p", 1)}, "run": run}),
        )
        .await;
        assert!(e.contains(field), "{field}: {e}");
    }
    // Nothing was added by the refused calls.
    ok_on(
        &server,
        "plan",
        json!({"driver": "a11y", "plan": plan_rev("p", 1)}),
    )
    .await;
}

#[tokio::test]
#[ignore = "the plan and run tools are disabled while handsfree is developed; plan_and_run is tested below"]
async fn plan_and_run_with_an_unknown_prerun_adds_nothing() {
    let server = build_handeye_server().unwrap();
    let e = err_on(
        &server,
        "plan_and_run",
        json!({"plan": {"driver": "a11y", "plan": plan_rev("p", 1)}, "run": {"prerun": "nope"}}),
    )
    .await;
    assert!(e.contains("unknown prerun run `nope`"), "{e}");
    ok_on(
        &server,
        "plan",
        json!({"driver": "a11y", "plan": plan_rev("p", 1)}),
    )
    .await;
}

#[tokio::test]
#[ignore = "the plan and run tools are disabled while handsfree is developed; plan_and_run is tested below"]
async fn a_driver_is_found_by_its_name_or_by_the_id_a_run_cxt_uses() {
    let server = build_handeye_server().unwrap();
    // `a11y` is the registered name, `xa11y` the driver's id (`run_cxt.driver_id`).
    let out = ok_on(
        &server,
        "plan",
        json!({"driver": "xa11y", "plan": plan_rev("p", 1)}),
    )
    .await;
    assert_eq!(out, json!({"plan_id": "p", "rev": 1}));
    // It is the same driver: the plan is already there under the other name.
    let e = err_on(
        &server,
        "plan",
        json!({"driver": "a11y", "plan": plan_rev("p", 1)}),
    )
    .await;
    assert!(e.contains("already exists"), "{e}");
    let e = err_on(
        &server,
        "plan",
        json!({"driver": "", "plan": plan_rev("q", 1)}),
    )
    .await;
    assert!(e.contains("a11y (id xa11y)"), "{e}");
}

#[test]
fn only_plan_and_run_is_offered() {
    let server = build_handeye_server().unwrap();
    assert!(server.get_tool("plan_and_run").is_some());
    assert!(server.get_tool("plan").is_none() && server.get_tool("run").is_none());
}

fn one_shot(id: &str) -> Value {
    json!({"plan": {"driver": "a11y", "plan": {"id": id, "rev": 1, "steps": []}}})
}

#[tokio::test]
async fn a_plan_sent_again_is_a_new_revision_never_an_error_and_never_the_old_plan() {
    let server = build_handeye_server().unwrap();
    let first = ok_on(&server, "plan_and_run", one_shot("again")).await;
    let second = ok_on(&server, "plan_and_run", one_shot("again")).await;
    let third = ok_on(&server, "plan_and_run", one_shot("again")).await;
    assert_eq!(
        (
            first["rev"].clone(),
            second["rev"].clone(),
            third["rev"].clone()
        ),
        (json!(1), json!(2), json!(3))
    );
}

#[tokio::test]
async fn the_driver_is_found_by_its_name_or_its_id_through_plan_and_run() {
    let server = build_handeye_server().unwrap();
    for driver in ["a11y", "xa11y"] {
        let mut args = one_shot(&format!("by-{driver}"));
        args["plan"]["driver"] = json!(driver);
        let out = ok_on(&server, "plan_and_run", args).await;
        assert_eq!(out["rev"], json!(1), "{driver}");
    }
    let mut args = one_shot("nobody");
    args["plan"]["driver"] = json!("nope");
    let e = err_on(&server, "plan_and_run", args).await;
    assert!(
        e.contains("unknown driver `nope`") && e.contains("a11y (id xa11y)"),
        "{e}"
    );
}

#[tokio::test]
async fn an_ended_runs_id_can_be_used_again() {
    let server = build_handeye_server().unwrap();
    for _ in 0..2 {
        let mut args = one_shot("reuse-id");
        args["run"] = json!({"run_id": "same"});
        let out = ok_on(&server, "plan_and_run", args).await;
        assert_eq!(out["run_id"], "same");
    }
}
