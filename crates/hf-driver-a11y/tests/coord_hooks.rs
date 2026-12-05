//! The a11y driver's hooks for the server's coordinating middleware: `step_turn` takes 5 seconds for
//! now, `eval_overrides` returns the args as they are, `id` is "xa11y". A call is the driver's when
//! its `run_cxt.driver_id` names it.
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
async fn eval_overrides_returns_the_args_as_they_are() {
    let driver = A11yDriver::default();
    let args = json!({"depth": 2, "run_cxt": {"args_overrides": {"depth": {"scheme": "cel", "kind": "json", "body": "1"}}}});
    let out = driver
        .eval_overrides(args.clone(), Some(args["run_cxt"].clone()))
        .await
        .unwrap();
    assert_eq!(out, args);
}

#[tokio::test]
async fn report_progress_is_an_empty_stub() {
    A11yDriver::default().report_progress(Some(0), Some("x".into()));
    A11yDriver::default().report_progress(None, None);
}

#[tokio::test]
async fn step_turn_returns_after_five_seconds() {
    let start = Instant::now();
    A11yDriver::default().step_turn(None).await;
    let took = start.elapsed();
    assert!(took >= Duration::from_secs(5), "{took:?}");
    assert!(took < Duration::from_secs(8), "{took:?}");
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

/// A call that names the driver waits for its `step_turn`: at least 5 seconds.
#[tokio::test]
async fn a_call_that_names_the_driver_waits_for_step_turn() {
    let took = timed_call(json!({"root": "[name=\"x\"]", "run_cxt": cxt("xa11y")})).await;
    assert!(took >= Duration::from_secs(5), "{took:?}");
}

/// A call without `run_cxt`, or one that names another driver, is not the driver's to coordinate.
#[tokio::test]
async fn a_call_that_names_no_or_another_driver_does_not_wait() {
    let none = timed_call(json!({"root": "[name=\"x\"]"})).await;
    let other = timed_call(json!({"root": "[name=\"x\"]", "run_cxt": cxt("other")})).await;
    assert!(none < Duration::from_secs(3), "{none:?}");
    assert!(other < Duration::from_secs(3), "{other:?}");
}
