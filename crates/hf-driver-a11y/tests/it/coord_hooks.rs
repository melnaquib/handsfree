//! The a11y driver's hooks for the server's coordinating middleware: `step_turn` waits for the
//! step's key (`run_step` adds it), `id` is "xa11y". A call is the driver's when
//! its `run_cxt.driver_id` names it. The whole path is in `do_run_steps.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::Arc;
use std::time::{Duration, Instant};

use hf_driver::{CoordMiddleware, Driver};
use hf_driver_a11y::A11yDriver;
use pmcp::shared::{Transport, TransportMessage};
use pmcp::types::capabilities::{ClientCapabilities, ServerCapabilities};
use pmcp::types::{
    CallToolRequest, ClientRequest, Implementation, InitializeRequest, Request, RequestId,
};
use pmcp::Server;
use serde_json::json;
use tokio::sync::mpsc;

/// The server's end of a pair of channels.
#[derive(Debug)]
struct ChannelTransport {
    to_client: mpsc::UnboundedSender<TransportMessage>,
    from_client: mpsc::UnboundedReceiver<TransportMessage>,
}

#[async_trait::async_trait]
impl Transport for ChannelTransport {
    async fn send(&mut self, message: TransportMessage) -> pmcp::Result<()> {
        let _ = self.to_client.send(message);
        Ok(())
    }

    async fn receive(&mut self) -> pmcp::Result<TransportMessage> {
        self.from_client
            .recv()
            .await
            .ok_or_else(|| pmcp::Error::internal("client closed"))
    }

    async fn close(&mut self) -> pmcp::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn the_driver_has_an_id_and_an_empty_description() {
    let driver = A11yDriver::default();
    assert_eq!(driver.id(), "xa11y");
    assert_eq!(driver.descr(), "");
}

#[tokio::test]
async fn report_progress_is_an_empty_stub() {
    A11yDriver::default().report_progress(Some(0), Some("x".into()));
    A11yDriver::default().report_progress(None, None);
}

#[tokio::test]
async fn step_turn_returns_at_once_without_a_run_cxt_or_with_one_that_does_not_parse() {
    let d = A11yDriver::default();
    let start = Instant::now();
    assert_eq!(d.step_turn(None).await, Ok(()));
    assert_eq!(d.step_turn(Some(json!("not a run_cxt"))).await, Ok(()));
    assert!(start.elapsed() < Duration::from_secs(1));
}

/// A step's call that arrives before its run exists waits for the run, then for its step.
#[tokio::test]
async fn a_step_call_that_comes_before_its_run_waits_for_the_run_and_then_the_step() {
    use hf_driver::{Run, SequencePlan};
    let d = A11yDriver::default();
    let cxt = json!({"driver_id": "xa11y", "plan_id": "p", "run_id": "r1", "step_id": "1"});
    let waiting = {
        let d = d.clone();
        tokio::spawn(async move { d.step_turn(Some(cxt)).await })
    };
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!waiting.is_finished(), "went through without its run");
    d.add_plan(Arc::new(SequencePlan::new("p"))).unwrap();
    d.add_run(Run::new("p", 1).with_id("r1")).unwrap();
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(
        !waiting.is_finished(),
        "went through before its step was released"
    );
    // The run releases the step; the tool's result unlocks `run_step`.
    let run = d.get_run("r1").unwrap();
    let releasing = {
        let d = d.clone();
        tokio::spawn(async move { d.run_step(&run, "1").await })
    };
    tokio::time::timeout(Duration::from_secs(5), waiting)
        .await
        .expect("the step call was not released")
        .unwrap();
    d.complete_step(
        Some(json!({"driver_id": "xa11y", "plan_id": "p", "run_id": "r1", "step_id": "1"})),
        Ok(json!("done")),
    );
    assert_eq!(releasing.await.unwrap().unwrap().step_result, json!("done"));
}

/// How long a `tools/call` takes through a server whose middleware has this driver's hooks.
async fn timed_call(args: serde_json::Value) -> Duration {
    let driver = A11yDriver::default();
    let hooks = driver.coord_hooks().expect("the a11y driver has hooks");
    let server = Server::builder()
        .name("t")
        .version("0")
        .capabilities(ServerCapabilities::tools_only())
        .tool_middleware(Arc::new(CoordMiddleware::new(vec![hooks])))
        .mcp_server(driver)
        .build()
        .unwrap();
    let (to_server, from_client) = mpsc::unbounded_channel();
    let (to_client, mut from_server) = mpsc::unbounded_channel();
    let transport = ChannelTransport {
        to_client,
        from_client,
    };
    let running = tokio::spawn(async move { server.run(transport).await });
    let init = InitializeRequest::new(Implementation::new("c", "0"), ClientCapabilities::default());
    to_server
        .send(TransportMessage::Request {
            id: RequestId::Number(1),
            request: Request::Client(Box::new(ClientRequest::Initialize(init))),
        })
        .unwrap();
    from_server.recv().await.expect("initialize reply");
    let start = Instant::now();
    let call = CallToolRequest::new("a11y_tree", args);
    to_server
        .send(TransportMessage::Request {
            id: RequestId::Number(2),
            request: Request::Client(Box::new(ClientRequest::CallTool(call))),
        })
        .unwrap();
    from_server.recv().await.expect("tools/call reply");
    let took = start.elapsed();
    drop(to_server);
    running.abort();
    took
}

fn cxt(driver_id: &str) -> serde_json::Value {
    json!({"driver_id": driver_id, "plan_id": "p", "run_id": "r", "step_id": "s"})
}

/// A call without `run_cxt`, or one that names another driver, is not the driver's to coordinate.
#[tokio::test]
async fn a_call_that_names_no_or_another_driver_does_not_wait() {
    let none = timed_call(json!({"root": "[name=\"x\"]"})).await;
    let other = timed_call(json!({"root": "[name=\"x\"]", "run_cxt": cxt("other")})).await;
    assert!(none < Duration::from_secs(3), "{none:?}");
    assert!(other < Duration::from_secs(3), "{other:?}");
}

/// A step call whose step will not run is rejected with the reason; it does not wait for ever.
#[tokio::test]
async fn a_step_that_will_not_run_is_rejected_not_left_waiting() {
    use hf_driver::{BranchDef, Node, Run, SequencePlan, StepSpec};
    let d = A11yDriver::default();
    let step = |t: &str| {
        Node::Step(StepSpec {
            title: t.into(),
            ..StepSpec::default()
        })
    };
    let branch = Node::Branch(BranchDef {
        title: String::new(),
        descr: String::new(),
        cond: hf_core::Expr {
            scheme: "cel".into(),
            kind: "bool".into(),
            body: "true".into(),
        },
        then: vec![step("then")],
        else_: vec![step("else")],
    });
    d.add_plan(Arc::new(
        SequencePlan::new("p").with_nodes(vec![step("a"), branch]),
    ))
    .unwrap();
    d.add_run(Run::new("p", 1).with_id("r1")).unwrap();
    let run = d.get_run("r1").unwrap();
    let cxt =
        |s: &str| Some(json!({"driver_id": "xa11y", "plan_id": "p", "run_id": "r1", "step_id": s}));
    // Branch 1 is taken: a call for branch 2's step is rejected at once.
    run.choose("2", 1);
    let rejected = tokio::time::timeout(Duration::from_secs(2), d.step_turn(cxt("2-2,1")))
        .await
        .expect("a step of a branch not taken waited");
    assert!(rejected.unwrap_err().contains("branch 1 was taken"));
    // A skipped step is rejected too.
    run.skip("1", "pre-condition 1 is false");
    let skipped = tokio::time::timeout(Duration::from_secs(2), d.step_turn(cxt("1")))
        .await
        .unwrap();
    assert!(skipped.unwrap_err().contains("was skipped"));
    // A step that may still run waits; it is rejected once the run is over without it.
    let waiting = {
        let d = d.clone();
        tokio::spawn(async move { d.step_turn(cxt("2-1,1")).await })
    };
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!waiting.is_finished());
    run.finish();
    let over = tokio::time::timeout(Duration::from_secs(2), waiting)
        .await
        .unwrap()
        .unwrap();
    assert!(over.unwrap_err().contains("the run is over"));
}
