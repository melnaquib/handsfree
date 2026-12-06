//! The steps are async: a step that waits for the human does not hold up another step (on a
//! runtime with one thread), and an async step is reached through a real pmcp server. One test
//! file, because the installed dialogs are process-wide.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use hf_driver::human::{self, DialogFuture};
use hf_driver_a11y::{A11yDriver, UserConfirmStepInput, WindowInfoStepInput};
use pmcp::shared::{Transport, TransportMessage};
use pmcp::types::capabilities::{ClientCapabilities, ServerCapabilities};
use pmcp::types::RequestId;
use pmcp::types::{CallToolRequest, ClientRequest, Implementation, InitializeRequest, Request};
use pmcp::{RequestHandlerExtra, Server};
use serde_json::json;
use tokio::sync::{mpsc, Notify};

const WINDOW: &str = r#"window[name="Main Window"]"#;

/// Opened by the test when the human "answers".
fn gate() -> &'static Arc<Notify> {
    static GATE: OnceLock<Arc<Notify>> = OnceLock::new();
    GATE.get_or_init(|| Arc::new(Notify::new()))
}

/// A confirm that waits for the gate, then says Yes.
fn slow_confirm(_: String, _: String, _: Option<Duration>) -> DialogFuture {
    Box::pin(async {
        gate().notified().await;
        true
    })
}

fn driver() -> A11yDriver {
    A11yDriver::with_provider(xa11y::mock::build_provider())
}

fn window_input() -> WindowInfoStepInput {
    serde_json::from_value(json!({ "window": WINDOW })).unwrap()
}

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
async fn a_step_waiting_for_the_human_does_not_stall_another_step() {
    assert!(human::install(slow_confirm, slow_confirm));
    let d = driver();
    let confirm = d.user_confirm(
        UserConfirmStepInput {
            run_cxt: None,
            message: "ok?".into(),
            title: None,
            timeout_ms: None,
        },
        RequestHandlerExtra::default(),
    );
    // Only after window_info has answered is the human's answer given. If the waiting step held the
    // runtime's one thread, window_info could not run and this would never finish.
    let other = async {
        let info = d
            .window_info(window_input(), RequestHandlerExtra::default())
            .await;
        gate().notify_one();
        info
    };
    let (confirmed, info) = tokio::time::timeout(Duration::from_secs(10), async {
        tokio::join!(confirm, other)
    })
    .await
    .expect("the steps stalled each other");
    assert!(confirmed.unwrap().confirmed);
    assert!(!info.unwrap().window.title.is_empty());
}

#[tokio::test]
async fn an_async_step_answers_a_tools_call_through_a_pmcp_server() {
    let server = Server::builder()
        .name("t")
        .version("0")
        .capabilities(ServerCapabilities::tools_only())
        .mcp_server(driver())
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
    let call = CallToolRequest::new("a11y_window_info", json!({ "window": WINDOW }));
    to_server
        .send(TransportMessage::Request {
            id: RequestId::Number(2),
            request: Request::Client(Box::new(ClientRequest::CallTool(call))),
        })
        .unwrap();
    let reply = from_server.recv().await.expect("tools/call reply");
    drop(to_server);
    running.abort();
    let text = format!("{reply:?}");
    assert!(text.contains("Main Window"), "{text}");
    assert!(text.contains("\"isError\": Bool(false)"), "{text}");
}
