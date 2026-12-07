//! A run of a plan through the whole path: `do_run` releases a step (`run_step` adds its key),
//! the client's tool call passes the middleware's `step_turn`, and the middleware reports the
//! tool's result to `complete_step`, which records it and unlocks `run_step`.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::Arc;
use std::time::Duration;

use hf_driver::CoordMiddleware;
use hf_driver::{Driver, Node, Run, RunEnd, SequencePlan, StepSpec};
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
        .map(|i| {
            Node::Step(StepSpec {
                title: i.to_string(),
                method: Some("a11y_tree".into()),
                ..StepSpec::default()
            })
        })
        .collect();
    d.add_plan(Arc::new(SequencePlan::new("p").with_nodes(nodes)))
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
