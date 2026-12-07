//! What the server offers for the driver: tool names, descriptions and schemas.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use hf_driver_a11y::A11yDriver;
use pmcp::types::capabilities::ServerCapabilities;
use pmcp::Server;

fn server() -> Server {
    Server::builder()
        .name("t")
        .version("0")
        .capabilities(ServerCapabilities::tools_only())
        .mcp_server(A11yDriver::default())
        .build()
        .unwrap()
}

const STEPS: [&str; 18] = [
    "call_llm",
    "call_jev",
    "window_info",
    "node_info",
    "tree",
    "user_confirm",
    "user_notify",
    "run_end",
    "focus",
    "close_window",
    "invoke",
    "click",
    "set_value",
    "type_text",
    "launch_program",
    "open_target",
    "clipboard_copy",
    "clipboard_paste",
];

#[test]
fn every_step_is_a_tool_named_with_the_prefix() {
    let server = server();
    for step in STEPS {
        assert!(
            server.get_tool(&format!("a11y_{step}")).is_some(),
            "a11y_{step}"
        );
        assert!(server.get_tool(step).is_none(), "{step} has no prefix");
    }
}

#[test]
fn a_tool_has_a_description_annotations_and_a_schema_with_run_cxt_last() {
    let server = server();
    let info = server
        .get_tool("a11y_tree")
        .unwrap()
        .metadata()
        .expect("metadata");
    println!("{}", serde_json::to_string_pretty(&info).unwrap());
    let schema = &info.input_schema;
    let props: Vec<_> = schema["properties"].as_object().unwrap().keys().collect();
    assert_eq!(props, ["root", "depth", "nodes", "run_cxt"]);
    assert_eq!(schema["required"], serde_json::json!(["root"]));
    assert!(info.description.as_deref().is_some_and(|d| !d.is_empty()));
}

#[test]
fn the_description_ends_with_the_notes() {
    let server = server();
    let description = |name: &str| {
        server
            .get_tool(name)
            .unwrap()
            .metadata()
            .unwrap()
            .description
            .unwrap()
    };
    println!("{}", description("a11y_user_confirm"));
    assert!(description("a11y_user_confirm").ends_with("# Notes\nplan: {human_ix: wait}"));
    assert!(description("a11y_tree").ends_with("# Notes"));
}

#[test]
fn the_clipboard_steps_are_act_steps_with_plain_inputs() {
    let server = server();
    for (name, props) in [
        ("a11y_clipboard_copy", vec!["text", "run_cxt"]),
        ("a11y_clipboard_paste", vec!["text", "chord", "run_cxt"]),
    ] {
        let info = server.get_tool(name).unwrap().metadata().unwrap();
        let schema = &info.input_schema;
        let got: Vec<_> = schema["properties"].as_object().unwrap().keys().collect();
        assert_eq!(got, props, "{name}");
        assert_eq!(schema["required"], serde_json::json!(["text"]), "{name}");
        let text = schema["properties"]["text"].to_string();
        assert!(!text.contains("scheme"), "{name}: no Expr in the input");
        let ann = serde_json::to_value(&info).unwrap();
        assert_eq!(ann["annotations"]["readOnlyHint"], false, "{name}");
    }
}
