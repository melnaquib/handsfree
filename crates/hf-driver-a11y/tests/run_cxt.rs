//! `run_cxt` on every step tool, seen the way a client sees it: the schema of each tool and
//! `tools/call` through a real pmcp server on an in-memory transport.
#![allow(clippy::unwrap_used, clippy::expect_used)]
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

const STEPS: [&str; 19] = [
    "call_llm",
    "call_jev",
    "window_info",
    "node_info",
    "list_windows",
    "search",
    "press_key",
    "type_keys",
    "tree",
    "user_confirm",
    "user_notify",
    "focus",
    "close_window",
    "invoke",
    "click",
    "set_value",
    "type_text",
    "launch_program",
    "open_target",
];

const WINDOW: &str = r#"window[name="Main Window"]"#;

fn server() -> Server {
    Server::builder()
        .name("t")
        .version("0")
        .capabilities(ServerCapabilities::tools_only())
        .mcp_server(A11yDriver::with_provider(xa11y::mock::build_provider()))
        .build()
        .unwrap()
}

/// The JSON-RPC reply to a `tools/call` of `tool`.
async fn call(tool: &str, args: Value) -> Value {
    let server = server();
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
    let call = CallToolRequest::new(tool, args);
    to_server
        .send(TransportMessage::Request {
            id: RequestId::Number(2),
            request: Request::Client(Box::new(ClientRequest::CallTool(call))),
        })
        .unwrap();
    let TransportMessage::Response(reply) = from_server.recv().await.expect("tools/call reply")
    else {
        panic!("not a response");
    };
    drop(to_server);
    running.abort();
    serde_json::to_value(reply).unwrap()
}

fn failed(reply: &Value) -> bool {
    reply.get("error").is_some() || reply["result"]["isError"] == json!(true)
}

#[test]
fn run_cxt_is_the_last_property_and_never_required_on_every_step() {
    let server = server();
    for step in STEPS {
        let info = server
            .get_tool(&format!("a11y_{step}"))
            .unwrap()
            .metadata()
            .expect("metadata");
        let schema = &info.input_schema;
        let props: Vec<_> = schema["properties"].as_object().unwrap().keys().collect();
        assert_eq!(props.last(), Some(&&"run_cxt".to_string()), "{step}");
        let required = schema["required"].as_array().cloned().unwrap_or_default();
        assert!(!required.contains(&json!("run_cxt")), "{step}");
    }
}

#[test]
fn run_cxt_has_args_overrides_in_its_schema() {
    let server = server();
    let info = server
        .get_tool("a11y_tree")
        .unwrap()
        .metadata()
        .expect("metadata");
    let text = serde_json::to_string(&info.input_schema).unwrap();
    assert!(text.contains("args_overrides"), "{text}");
}

#[tokio::test]
async fn args_overrides_are_ignored_the_step_runs_with_the_arguments_as_sent() {
    let plain = call("a11y_tree", json!({"root": WINDOW, "depth": 1})).await;
    assert!(!failed(&plain), "{plain}");
    let expr = json!({"scheme": "jsonata", "kind": "expr", "body": "1 + 1"});
    let cxt = json!({
        "driver_id": "a11y", "plan_id": "p", "run_id": "r", "step_id": "s",
        "args_overrides": {"depth": expr, "root": expr}
    });
    let with = call(
        "a11y_tree",
        json!({"root": WINDOW, "depth": 1, "run_cxt": cxt}),
    )
    .await;
    assert!(!failed(&with), "{with}");
    assert_eq!(with["result"], plain["result"]);
}

#[tokio::test]
async fn an_expr_as_the_value_of_a_plain_argument_is_an_invalid_argument() {
    let expr = json!({"scheme": "jsonata", "kind": "expr", "body": "1 + 1"});
    let reply = call("a11y_tree", json!({"root": WINDOW, "depth": expr})).await;
    assert!(failed(&reply), "{reply}");
}
