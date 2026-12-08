//! The coordinating middleware, reached the way a client reaches it: a `tools/call` through a
//! real pmcp server on an in-memory transport. The step fails (an `Expr` target is not resolved
//! yet) but the middleware runs before the tool, so `step_turn` has seen the call's `run_cxt` (a call that
//! names no driver in it is not coordinated).
#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::{Arc, Mutex};

use hf_driver::{CoordMiddleware, DriverHooks, StepTurn};
use hf_driver_a11y::A11yDriver;
use pmcp::shared::{Transport, TransportMessage};
use pmcp::types::capabilities::{ClientCapabilities, ServerCapabilities};
use pmcp::types::{
    CallToolRequest, ClientRequest, Implementation, InitializeRequest, Request, RequestId,
};
use pmcp::Server;
use serde_json::{json, Value};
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

type Seen = Arc<Mutex<Vec<Option<Value>>>>;

/// A server for the driver, with a middleware that records what `step_turn` was given.
fn server() -> (Server, Seen) {
    let seen: Seen = Arc::default();
    let log = Arc::clone(&seen);
    let turn: StepTurn = Arc::new(move |run_cxt| {
        let log = Arc::clone(&log);
        Box::pin(async move {
            log.lock().unwrap().push(run_cxt);
            Ok(())
        })
    });
    let driver = A11yDriver::default();
    let middleware = CoordMiddleware::new(vec![DriverHooks::new("a11y", turn)]);
    let server = Server::builder()
        .name("t")
        .version("0")
        .capabilities(ServerCapabilities::tools_only())
        .tool_middleware(Arc::new(middleware))
        .mcp_server(driver)
        .build()
        .unwrap();
    (server, seen)
}

async fn call(args: Value) -> Seen {
    let (server, seen) = server();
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
    let call = CallToolRequest::new("a11y_tree", args);
    to_server
        .send(TransportMessage::Request {
            id: RequestId::Number(2),
            request: Request::Client(Box::new(ClientRequest::CallTool(call))),
        })
        .unwrap();
    from_server.recv().await.expect("tools/call reply");
    drop(to_server);
    running.abort();
    seen
}

fn root() -> Value {
    json!({"scheme": "xa11y_stable_id", "kind": "element", "body": "abc"})
}

#[tokio::test]
async fn step_turn_gets_the_run_cxt_of_the_call() {
    let cxt = json!({"driver_id": "a11y", "plan_id": "p", "run_id": "r", "step_id": "s"});
    let seen = call(json!({"root": root(), "run_cxt": cxt})).await;
    assert_eq!(*seen.lock().unwrap(), [Some(cxt)]);
}

#[tokio::test]
async fn a_call_without_run_cxt_is_not_coordinated() {
    let seen = call(json!({"root": root()})).await;
    assert!(seen.lock().unwrap().is_empty());
}
