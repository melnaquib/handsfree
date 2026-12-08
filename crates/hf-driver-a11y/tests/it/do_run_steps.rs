//! A run of a plan through the whole path: `do_run` releases a step (`run_step` adds its key),
//! the client's tool call passes the middleware's `step_turn`, and the middleware reports the
//! tool's result to `complete_step`, which records it and unlocks `run_step`.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::Arc;
use std::time::Duration;

use hf_driver::CoordMiddleware;
use hf_driver::{Driver, Run, RunEnd, SequencePlan, StepSpec};
use hf_driver_a11y::A11yDriver;
use pmcp::shared::{Transport, TransportMessage};
use pmcp::types::capabilities::{ClientCapabilities, ServerCapabilities};
use pmcp::types::{
    CallToolRequest, ClientRequest, Implementation, InitializeRequest, Request, RequestId,
};
use pmcp::Server;
use serde_json::{json, Value};
use tokio::sync::mpsc;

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

const WINDOW: &str = r#"window[name="Main Window"]"#;

struct Client {
    to_server: mpsc::UnboundedSender<TransportMessage>,
    from_server: mpsc::UnboundedReceiver<TransportMessage>,
    running: tokio::task::JoinHandle<()>,
}

impl Client {
    async fn start(driver: &A11yDriver) -> Self {
        let hooks = driver.coord_hooks().expect("hooks");
        let server = Server::builder()
            .name("t")
            .version("0")
            .capabilities(ServerCapabilities::tools_only())
            .tool_middleware(Arc::new(CoordMiddleware::new(vec![hooks])))
            .mcp_server(driver.clone())
            .build()
            .unwrap();
        let (to_server, from_client) = mpsc::unbounded_channel();
        let (to_client, mut from_server) = mpsc::unbounded_channel();
        let transport = ChannelTransport {
            to_client,
            from_client,
        };
        let running = tokio::spawn(async move {
            let _ = server.run(transport).await;
        });
        let init =
            InitializeRequest::new(Implementation::new("c", "0"), ClientCapabilities::default());
        to_server
            .send(TransportMessage::Request {
                id: RequestId::Number(1),
                request: Request::Client(Box::new(ClientRequest::Initialize(init))),
            })
            .unwrap();
        from_server.recv().await.expect("initialize reply");
        Client {
            to_server,
            from_server,
            running,
        }
    }

    /// Sends a `tools/call` of `a11y_tree` that names `step_id` of `run_id`.
    fn call(&self, n: i64, run_id: &str, step_id: &str, root: &str) {
        let args = json!({
            "root": root, "depth": 1,
            "run_cxt": {"driver_id": "xa11y", "plan_id": "p", "run_id": run_id, "step_id": step_id}
        });
        self.to_server
            .send(TransportMessage::Request {
                id: RequestId::Number(n),
                request: Request::Client(Box::new(ClientRequest::CallTool(CallToolRequest::new(
                    "a11y_tree",
                    args,
                )))),
            })
            .unwrap();
    }

    /// Sends a `tools/call` of `a11y_eval` that names `step_id` of `run_id`.
    fn call_eval(&self, n: i64, run_id: &str, step_id: &str, predicate: &str) {
        let args = json!({
            "predicate": {"scheme": "cel", "kind": "json", "body": predicate},
            "run_cxt": {"driver_id": "xa11y", "plan_id": "p", "run_id": run_id, "step_id": step_id}
        });
        self.to_server
            .send(TransportMessage::Request {
                id: RequestId::Number(n),
                request: Request::Client(Box::new(ClientRequest::CallTool(CallToolRequest::new(
                    "a11y_eval",
                    args,
                )))),
            })
            .unwrap();
    }

    async fn reply(&mut self) -> Value {
        let got = tokio::time::timeout(Duration::from_secs(10), self.from_server.recv())
            .await
            .expect("no reply within 10 s");
        let TransportMessage::Response(r) = got.expect("reply") else {
            panic!("not a response");
        };
        serde_json::to_value(r).unwrap()
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.running.abort();
    }
}

fn driver_with_plan(steps: usize) -> (A11yDriver, String) {
    let d =
        A11yDriver::with_provider(xa11y::mock::build_provider()).with_step_delays(Some(0), Some(0));
    let nodes = (1..=steps)
        .map(|i| StepSpec {
            title: i.to_string(),
            method: Some("a11y_tree".into()),
            ..StepSpec::default()
        })
        .collect();
    d.add_plan(Arc::new(SequencePlan::new("p").with_steps(nodes)))
        .unwrap();
    let id = d.add_run(Run::new("p", 1)).unwrap();
    (d, id)
}

#[tokio::test]
async fn the_steps_go_in_order_and_their_tool_results_are_recorded() {
    let (d, id) = driver_with_plan(2);
    let mut client = Client::start(&d).await;
    let doing = {
        let (d, id) = (d.clone(), id.clone());
        tokio::spawn(async move { d.do_run(&id).await })
    };
    // The server takes one request at a time, so the client calls the steps in their order.
    client.call(2, &id, "1", WINDOW);
    let a = client.reply().await;
    client.call(3, &id, "2", WINDOW);
    let b = client.reply().await;
    assert!(
        a.get("error").is_none() && b.get("error").is_none(),
        "{a} {b}"
    );
    assert_eq!(doing.await.unwrap(), Ok(()));
    let run = d.get_run(&id).unwrap();
    assert_eq!(run.ended(), None);
    let done = run.completed();
    assert_eq!(done.len(), 2, "{done:?}");
    assert!(done["1"].value.is_object() || done["1"].value.is_array());
    assert_eq!(run.pre_conds("1"), Some(vec![]));
    assert_eq!(run.post_conds("2"), Some(vec![]));
    assert_eq!(run.results().len(), 2);
    assert!(done["1"].end <= done["2"].end);
    // The run is over: its engine is gone.
    assert!(d.engine(&id).is_none());
}

#[tokio::test]
async fn a_tool_that_fails_fails_the_run() {
    let (d, id) = driver_with_plan(2);
    let mut client = Client::start(&d).await;
    let doing = {
        let (d, id) = (d.clone(), id.clone());
        tokio::spawn(async move { d.do_run(&id).await })
    };
    client.call(2, &id, "1", "no such window ???");
    let _ = client.reply().await;
    assert_eq!(doing.await.unwrap(), Ok(()));
    let run = d.get_run(&id).unwrap();
    assert_eq!(run.ended(), Some(RunEnd::Failure));
    assert_eq!(run.failure().unwrap().step_id, "1");
    assert!(run.completed().is_empty());
}

fn cel(body: &str) -> hf_core::Expr {
    hf_core::Expr {
        scheme: "cel".into(),
        kind: "bool".into(),
        body: body.into(),
    }
}

fn driver_with_steps(specs: Vec<StepSpec>) -> (A11yDriver, String) {
    let d =
        A11yDriver::with_provider(xa11y::mock::build_provider()).with_step_delays(Some(0), Some(0));
    d.add_plan(Arc::new(SequencePlan::new("p").with_steps(specs)))
        .unwrap();
    let id = d.add_run(Run::new("p", 1)).unwrap();
    (d, id)
}

fn doing(
    d: &A11yDriver,
    id: &str,
) -> tokio::task::JoinHandle<Result<(), hf_driver::DriverPlanError>> {
    let (d, id) = (d.clone(), id.to_string());
    tokio::spawn(async move { d.do_run(&id).await })
}

#[tokio::test]
async fn conditions_are_evaluated_by_cel_over_the_results_of_the_steps_done() {
    let (d, id) = driver_with_steps(vec![
        StepSpec {
            post_conds: vec![cel("size(steps) == 1 && steps['1'] != null")],
            ..StepSpec::default()
        },
        StepSpec {
            pre_conds: vec![cel("'1' in steps"), cel("!('2' in steps)")],
            ..StepSpec::default()
        },
    ]);
    let mut client = Client::start(&d).await;
    let running = doing(&d, &id);
    for (n, step) in [(2, "1"), (3, "2")] {
        client.call(n, &id, step, WINDOW);
        let reply = client.reply().await;
        assert!(reply.get("error").is_none(), "{reply}");
    }
    assert_eq!(running.await.unwrap(), Ok(()));
    let run = d.get_run(&id).unwrap();
    assert_eq!(run.ended(), None);
    assert_eq!(run.post_conds("1"), Some(vec![true]));
    assert_eq!(run.pre_conds("2"), Some(vec![true, true]));
}

#[tokio::test]
async fn a_false_pre_condition_skips_the_step_and_the_next_one_goes() {
    let (d, id) = driver_with_steps(vec![
        StepSpec {
            pre_conds: vec![cel("1 == 2")],
            ..StepSpec::default()
        },
        StepSpec::default(),
    ]);
    let mut client = Client::start(&d).await;
    let running = doing(&d, &id);
    client.call(2, &id, "2", WINDOW);
    let reply = client.reply().await;
    assert!(reply.get("error").is_none(), "{reply}");
    assert_eq!(running.await.unwrap(), Ok(()));
    let run = d.get_run(&id).unwrap();
    assert!(run.skipped().contains_key("1"));
    assert_eq!(run.pre_conds("1"), Some(vec![false]));
    assert_eq!(run.completed().len(), 1);
}

#[tokio::test]
async fn a_condition_that_cannot_be_evaluated_fails_the_run_with_its_message() {
    let (d, id) = driver_with_steps(vec![StepSpec {
        pre_conds: vec![cel("steps['9'] == 1")],
        ..StepSpec::default()
    }]);
    assert_eq!(d.do_run(&id).await, Ok(()));
    let run = d.get_run(&id).unwrap();
    assert_eq!(run.ended(), Some(RunEnd::Failure));
    let failure = run.failure().unwrap();
    assert_eq!(failure.step_id, "1");
    assert!(
        failure.message.contains("steps['9']"),
        "{}",
        failure.message
    );
}

#[tokio::test]
async fn a_false_post_condition_fails_the_run() {
    let (d, id) = driver_with_steps(vec![StepSpec {
        post_conds: vec![cel("steps['1'] == 'never'")],
        ..StepSpec::default()
    }]);
    let mut client = Client::start(&d).await;
    let running = doing(&d, &id);
    client.call(2, &id, "1", WINDOW);
    let _ = client.reply().await;
    assert_eq!(running.await.unwrap(), Ok(()));
    let run = d.get_run(&id).unwrap();
    assert_eq!(run.ended(), Some(RunEnd::Failure));
    assert!(run.failure().unwrap().message.contains("post-condition 1"));
}

/// A step with two branches, each of one step.
fn branch() -> StepSpec {
    StepSpec {
        title: "pick".into(),
        branches: vec![vec![StepSpec::default()], vec![StepSpec::default()]],
        ..StepSpec::default()
    }
}

/// Runs step 1, step 2 (an `a11y_eval` of `predicate`, with two branches) and step 3, calling the
/// step tools for `called` in order.
async fn run_with_branch(predicate: &str, called: &[&str]) -> (A11yDriver, String) {
    let (d, id) = driver_with_steps(vec![StepSpec::default(), branch(), StepSpec::default()]);
    let mut client = Client::start(&d).await;
    let running = doing(&d, &id);
    for (n, step) in called.iter().enumerate() {
        let n = i64::try_from(n).unwrap() + 2;
        if *step == "2" {
            client.call_eval(n, &id, step, predicate);
        } else {
            client.call(n, &id, step, WINDOW);
        }
        let reply = client.reply().await;
        assert!(reply.get("error").is_none(), "{reply}");
    }
    assert_eq!(running.await.unwrap(), Ok(()));
    (d, id)
}

#[tokio::test]
async fn an_eval_steps_value_picks_the_first_branch() {
    // `cond ? 1 : 2`, or just the bool: both mean branch 1 when true.
    for predicate in ["'1' in steps ? 1 : 2", "size(steps) == 1"] {
        let (d, id) = run_with_branch(predicate, &["1", "2", "2-1,1", "3"]).await;
        let run = d.get_run(&id).unwrap();
        assert_eq!(run.ended(), None, "{predicate}");
        assert_eq!(run.branches()["2"], 1, "{predicate}");
        let done: Vec<_> = run.completed().into_keys().collect();
        assert_eq!(done, ["1", "2", "2-1,1", "3"], "{predicate}");
    }
}

#[tokio::test]
async fn an_eval_steps_value_picks_the_second_branch() {
    for predicate in ["'1' in steps ? 2 : 1", "steps['1'] == null"] {
        let (d, id) = run_with_branch(predicate, &["1", "2", "2-2,1", "3"]).await;
        let run = d.get_run(&id).unwrap();
        assert_eq!(run.branches()["2"], 2, "{predicate}");
        let done: Vec<_> = run.completed().into_keys().collect();
        assert_eq!(done, ["1", "2", "2-2,1", "3"], "{predicate}");
    }
}

#[tokio::test]
async fn a_number_with_no_branch_warns_and_no_branch_goes() {
    let (d, id) = run_with_branch("size(steps) + 4", &["1", "2", "3"]).await;
    let run = d.get_run(&id).unwrap();
    assert!(run
        .warnings()
        .iter()
        .any(|w| w.step_id == "2" && w.message.contains("does not exist")));
    assert_eq!(run.ended(), None);
    assert!(run.completed().contains_key("3"));
}

#[tokio::test]
async fn an_expression_that_cannot_be_evaluated_fails_the_step_and_the_run() {
    let (d, id) = driver_with_steps(vec![StepSpec::default()]);
    let mut client = Client::start(&d).await;
    let running = doing(&d, &id);
    client.call_eval(2, &id, "1", "steps['9'] == 1");
    let _ = client.reply().await;
    assert_eq!(running.await.unwrap(), Ok(()));
    let run = d.get_run(&id).unwrap();
    assert_eq!(run.ended(), Some(RunEnd::Failure));
    assert_eq!(run.failure().unwrap().step_id, "1");
}
