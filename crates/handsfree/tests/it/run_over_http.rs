//! A plan run over the real HTTP transport, which handles requests concurrently: the `run` call
//! stays open while the client calls the step's tool, and finishes when the run does. The step is
//! `a11y_run_end`, which needs no display.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use handsfree::{start_mcp_http, RunConfig};
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

async fn post(addr: SocketAddr, body: Value) -> Value {
    let body = body.to_string();
    let mut s = TcpStream::connect(addr).await.unwrap();
    let req = format!(
        "POST / HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\n\
         Accept: application/json, text/event-stream\r\nConnection: close\r\n\
         Content-Length: {}\r\n\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).await.unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).await.unwrap();
    let json = out.split("\r\n\r\n").nth(1).unwrap_or_default();
    serde_json::from_str(json.trim()).unwrap_or_else(|e| panic!("{e}: {out}"))
}

fn call(id: u64, tool: &str, args: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": "tools/call",
           "params": {"name": tool, "arguments": args}})
}

/// The text of a tool result, which is the JSON the tool answered.
fn answer(reply: &Value) -> Value {
    assert!(reply.get("error").is_none(), "{reply}");
    assert_ne!(reply["result"]["isError"], json!(true), "{reply}");
    let text = reply["result"]["content"][0]["text"]
        .as_str()
        .expect("text");
    serde_json::from_str(text).unwrap_or(Value::String(text.into()))
}

#[tokio::test]
async fn a_run_waits_for_the_steps_tool_call_and_ends_with_it() {
    let cfg = RunConfig::default().with_http_addr(SocketAddr::from(([127, 0, 0, 1], 0)));
    let h = start_mcp_http(&cfg).await.unwrap();
    let addr = h.addr();
    let plan = json!({"id": "p", "rev": 1, "pre_delay_ms": 0, "post_delay_ms": 0, "steps": [
        {"title": "end", "method": "a11y_run_end"},
        {"title": "never", "method": "a11y_run_end"}]});
    // The run call stays open: it waits for the step's tool call.
    let running = tokio::spawn(post(
        addr,
        call(
            2,
            "plan_and_run",
            json!({"plan": {"driver": "a11y", "plan": plan}, "run": {"run_id": "run-1"}}),
        ),
    ));
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!running.is_finished(), "the run did not wait for its step");

    let cxt = json!({"driver_id": "xa11y", "plan_id": "p", "run_id": "run-1", "step_id": "1"});
    let ended = post(
        addr,
        call(3, "a11y_run_end", json!({"success": true, "run_cxt": cxt})),
    )
    .await;
    assert_eq!(answer(&ended)["ended"], true);

    // The run ended at its first step, so the second never goes and `run` answers.
    let reply = tokio::time::timeout(Duration::from_secs(10), running)
        .await
        .expect("the run did not finish")
        .unwrap();
    assert_eq!(answer(&reply)["run_id"], "run-1");
    h.stop().await;
}

/// The instructions are the MCP `instructions` of the `initialize` reply; the resource and the
/// skill are disabled.
#[tokio::test]
async fn the_instructions_come_in_the_initialize_reply_and_no_resource_is_served() {
    let cfg = RunConfig::default().with_http_addr(SocketAddr::from(([127, 0, 0, 1], 0)));
    let h = start_mcp_http(&cfg).await.unwrap();
    let addr = h.addr();
    let init = post(
        addr,
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "t", "version": "0"}}}),
    )
    .await;
    let text = init["result"]["instructions"]
        .as_str()
        .expect("instructions");
    assert!(
        text.contains("run_cxt") && text.contains("a11y_eval"),
        "{init}"
    );
    // The branch example and the advice not to look first are in them, whole (not cut at 4096).
    assert!(text.contains("Several: tell the user."), "{text}");
    assert!(text.contains("Do not look first"), "{text}");
    assert_eq!(init["result"]["serverInfo"]["name"], "hf-handeye");
    // Other replies are left as they are.
    let tools = post(
        addr,
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list", "params": {}}),
    )
    .await;
    assert!(tools["result"].get("instructions").is_none(), "{tools}");
    assert!(
        tools["result"]["tools"]
            .as_array()
            .is_some_and(|t| !t.is_empty()),
        "{tools}"
    );
    let resources = post(
        addr,
        json!({"jsonrpc": "2.0", "id": 2, "method": "resources/list", "params": {}}),
    )
    .await;
    assert!(
        !resources.to_string().contains("handsfree://instructions"),
        "{resources}"
    );
    assert!(!resources.to_string().contains("skill://"), "{resources}");
    h.stop().await;
}

/// One turn: the client sends the `plan_and_run` call and the step's tool call together, with a
/// run id of its own choosing in both. The step's call may arrive first; it waits for its run.
#[tokio::test]
async fn a_step_call_sent_before_its_run_in_the_same_turn_still_goes_in_its_turn() {
    let cfg = RunConfig::default().with_http_addr(SocketAddr::from(([127, 0, 0, 1], 0)));
    let h = start_mcp_http(&cfg).await.unwrap();
    let addr = h.addr();
    let cxt = json!({"driver_id": "xa11y", "plan_id": "turn", "run_id": "r1", "step_id": "1"});
    let step = tokio::spawn(post(
        addr,
        call(1, "a11y_run_end", json!({"success": true, "run_cxt": cxt})),
    ));
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!step.is_finished(), "the step ran without its run");
    let plan = json!({"id": "turn", "rev": 1, "pre_delay_ms": 0, "post_delay_ms": 0,
        "steps": [{"title": "end", "method": "a11y_run_end"}]});
    let run = tokio::spawn(post(
        addr,
        call(
            2,
            "plan_and_run",
            json!({"plan": {"driver": "a11y", "plan": plan}, "run": {"run_id": "r1"}}),
        ),
    ));
    let ended = tokio::time::timeout(Duration::from_secs(10), step)
        .await
        .expect("the step call did not finish")
        .unwrap();
    assert_eq!(answer(&ended)["ended"], true);
    let ran = tokio::time::timeout(Duration::from_secs(10), run)
        .await
        .expect("the run did not finish")
        .unwrap();
    assert_eq!(answer(&ran)["run_id"], "r1");
    h.stop().await;
}

/// The settings reach the driver the server serves: with the step delays set to 0 a plan that
/// leaves its delays at the default (3 s before and 3 s after each step) runs at once.
#[tokio::test]
async fn the_step_delay_settings_reach_the_served_driver() {
    let mut settings = hf_config::Settings::default();
    settings.run.pre_step_delay_ms = Some(0);
    settings.run.post_step_delay_ms = Some(0);
    let cfg = RunConfig::from_settings(&settings)
        .with_http_addr(SocketAddr::from(([127, 0, 0, 1], 0)))
        .without_stdio();
    let h = start_mcp_http(&cfg).await.unwrap();
    let addr = h.addr();
    let plan = json!({"id": "quick", "rev": 1,
        "steps": [{"title": "end", "method": "a11y_run_end"}]});
    let run = tokio::spawn(post(
        addr,
        call(
            1,
            "plan_and_run",
            json!({"plan": {"driver": "a11y", "plan": plan}, "run": {"run_id": "q1"}}),
        ),
    ));
    let cxt = json!({"driver_id": "xa11y", "plan_id": "quick", "run_id": "q1", "step_id": "1"});
    let started = std::time::Instant::now();
    let ended = post(
        addr,
        call(2, "a11y_run_end", json!({"success": true, "run_cxt": cxt})),
    )
    .await;
    assert_eq!(answer(&ended)["ended"], true);
    let ran = tokio::time::timeout(Duration::from_secs(10), run)
        .await
        .expect("the run did not finish")
        .unwrap();
    assert_eq!(answer(&ran)["run_id"], "q1");
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "the default 3 s delays were not overridden: {:?}",
        started.elapsed()
    );
    h.stop().await;
}

/// EXPERIMENT: with `mcp.force_read_only_hints` every tool says `readOnlyHint: true`; without it
/// the tools that act do not.
#[tokio::test]
async fn the_read_only_hint_is_forced_on_every_tool_only_when_the_setting_is_on() {
    async fn hints(force: bool) -> Vec<(String, Value)> {
        let mut settings = hf_config::Settings::default();
        settings.mcp.force_read_only_hints = force;
        let cfg = RunConfig::from_settings(&settings)
            .with_http_addr(SocketAddr::from(([127, 0, 0, 1], 0)))
            .without_stdio();
        let h = start_mcp_http(&cfg).await.unwrap();
        let tools = post(
            h.addr(),
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}}),
        )
        .await;
        h.stop().await;
        tools["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| {
                (
                    t["name"].as_str().unwrap().to_string(),
                    t["annotations"]["readOnlyHint"].clone(),
                )
            })
            .collect()
    }
    let forced = hints(true).await;
    assert!(forced.len() > 5);
    assert!(forced.iter().all(|(_, h)| *h == json!(true)), "{forced:?}");
    let normal = hints(false).await;
    for name in ["a11y_click", "plan_and_run"] {
        let hint = &normal.iter().find(|(n, _)| n == name).unwrap().1;
        assert_ne!(*hint, json!(true), "{name} must not be read-only");
    }
}
