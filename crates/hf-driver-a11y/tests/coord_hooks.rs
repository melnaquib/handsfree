//! The a11y driver's own coordinating middleware (installed by `init`): `step_turn` takes 5
//! seconds for now, `eval_overrides` returns the args as they are, `id` is "xa11y".
#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::time::{Duration, Instant};

use hf_driver::Driver;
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

/// The middleware that `init` installs waits for `step_turn`, so a call through a server takes
/// at least those 5 seconds, and the tool still runs with the args as they were.
#[tokio::test]
async fn init_installs_a_middleware_that_waits_for_step_turn() {
    let driver = A11yDriver::default();
    driver.init();
    let server = Server::builder()
        .name("t")
        .version("0")
        .capabilities(ServerCapabilities::tools_only())
        .tool_middleware(driver.coord_middleware().unwrap())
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
    let call = CallToolRequest::new("a11y_tree", json!({"root": "[name=\"x\"]"}));
    to_server
        .send(TransportMessage::Request {
            id: RequestId::Number(2),
            request: Request::Client(Box::new(ClientRequest::CallTool(call))),
        })
        .unwrap();
    from_server.recv().await.expect("tools/call reply");
    assert!(
        start.elapsed() >= Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
    drop(to_server);
    running.abort();
}
