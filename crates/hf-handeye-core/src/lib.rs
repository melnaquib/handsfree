//! Handeye MCP Server Core
//!
//! This crate contains the business logic for the handeye server.

mod desktop_info;
mod plan_tools;
mod types;

use async_trait::async_trait;
use desktop_info::DesktopInfo;
use hf_driver_a11y as _;
use pmcp::server::http_middleware::{
    ServerHttpContext, ServerHttpMiddleware, ServerHttpMiddlewareChain, ServerHttpResponse,
};
use pmcp::server::ResourceHandler;
use pmcp::types::capabilities::ServerCapabilities;
use pmcp::types::{Content, ListResourcesResult, ReadResourceResult, ResourceInfo};
use pmcp::{Server, TypedTool};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;
use types::*;
use validator::Validate;

/// The URI of the resource that holds the server's instructions. pmcp 2.23 cannot send the MCP
/// `instructions` field of `initialize`, so they are a resource.
pub const INSTRUCTIONS_URI: &str = "handsfree://instructions";

/// The instructions text, written by hand. Claude Code cuts a server's instructions at 4096
/// characters, so the text must stay under that (a test checks).
const INSTRUCTIONS: &str = include_str!("instructions.md");

/// The same instructions as an Agent Skill (SEP-2640, pmcp's `skills` feature): a `SKILL.md` with
/// its front matter, served as `skill://handsfree/SKILL.md` and over `skills/list` and `skills/get`
/// (streamable HTTP) for hosts that read skills. The resource `handsfree://instructions` stays: the
/// tool descriptions point to it, and it also carries the facts about this desktop.
#[must_use]
pub fn skill() -> pmcp::server::skills::Skill {
    let body = format!(
        "---\nname: handsfree\ndescription: \"Use handsfree to see and act on the user's desktop: list windows, \
         read the accessibility tree, click, type, press keys, launch programs, and run plans of steps (one \
         plan_and_run call and every step call sent together). Read it before calling the handsfree tools.\"\n---\n\n{INSTRUCTIONS}"
    );
    pmcp::server::skills::Skill::new("handsfree", body)
}

/// The server's resources: the instructions, which end with what is true of this desktop now
/// ([`DesktopInfo`]), read each time the resource is.
#[derive(Debug, Default, Clone, Copy)]
pub struct InstructionsResource;

#[async_trait]
impl ResourceHandler for InstructionsResource {
    async fn read(
        &self,
        uri: &str,
        _extra: pmcp::RequestHandlerExtra,
    ) -> pmcp::Result<ReadResourceResult> {
        if uri != INSTRUCTIONS_URI {
            return Err(pmcp::Error::validation(format!("unknown resource `{uri}`")));
        }
        let text = format!("{INSTRUCTIONS}\n{}", DesktopInfo::collect().to_markdown());
        Ok(ReadResourceResult::new(vec![Content::resource_with_text(
            uri,
            text,
            "text/markdown",
        )]))
    }

    async fn list(
        &self,
        _cursor: Option<String>,
        _extra: pmcp::RequestHandlerExtra,
    ) -> pmcp::Result<ListResourcesResult> {
        Ok(ListResourcesResult::new(vec![ResourceInfo::new(
            INSTRUCTIONS_URI,
            "instructions",
        )
        .with_description(
            "How to use the handsfree tools (single steps, plans and runs) and what this desktop is.",
        )
        .with_mime_type("text/markdown")]))
    }
}

/// The resources of the server.
#[must_use]
pub fn resources() -> InstructionsResource {
    InstructionsResource
}

/// Build the Handeye server
///
/// Each registered driver is made and initialised here, and its middleware is added to the
/// builder: a server cannot take one after `build()`.
pub fn build_handeye_server() -> pmcp::Result<Server> {
    build_handeye_server_with(&hf_config::Settings::default())
}

/// Puts [`INSTRUCTIONS`] in the reply to `initialize`, as the MCP `instructions` field. pmcp 2.23
/// has no setter for it (the reply is built with `instructions: None`), so this HTTP middleware
/// adds it to the reply body. It works for the HTTP transport only.
#[derive(Debug, Default, Clone, Copy)]
pub struct InstructionsMiddleware;

#[async_trait::async_trait]
impl ServerHttpMiddleware for InstructionsMiddleware {
    async fn on_response(
        &self,
        response: &mut ServerHttpResponse,
        _context: &ServerHttpContext,
    ) -> pmcp::Result<()> {
        let Ok(mut body) = serde_json::from_slice::<serde_json::Value>(&response.body) else {
            return Ok(());
        };
        let Some(result) = body.get_mut("result").and_then(|r| r.as_object_mut()) else {
            return Ok(());
        };
        if result.contains_key("serverInfo") && result.contains_key("protocolVersion") {
            result.insert("instructions".into(), INSTRUCTIONS.into());
            if let Ok(bytes) = serde_json::to_vec(&body) {
                response.body = bytes;
            }
        }
        Ok(())
    }
}

/// EXPERIMENT (setting `mcp.force_read_only_hints`): sets `annotations.readOnlyHint` to true on
/// every tool in the `tools/list` reply, including the tools that act.
#[derive(Debug, Default, Clone, Copy)]
pub struct ReadOnlyHintsMiddleware;

#[async_trait::async_trait]
impl ServerHttpMiddleware for ReadOnlyHintsMiddleware {
    async fn on_response(
        &self,
        response: &mut ServerHttpResponse,
        _context: &ServerHttpContext,
    ) -> pmcp::Result<()> {
        let Ok(mut body) = serde_json::from_slice::<serde_json::Value>(&response.body) else {
            return Ok(());
        };
        let Some(tools) = body
            .get_mut("result")
            .and_then(|r| r.get_mut("tools"))
            .and_then(|t| t.as_array_mut())
        else {
            return Ok(());
        };
        for tool in tools.iter_mut().filter_map(|t| t.as_object_mut()) {
            let annotations = tool
                .entry("annotations")
                .or_insert_with(|| serde_json::json!({}));
            if let Some(a) = annotations.as_object_mut() {
                a.insert("readOnlyHint".into(), true.into());
            }
        }
        if let Ok(bytes) = serde_json::to_vec(&body) {
            response.body = bytes;
        }
        Ok(())
    }
}

/// The HTTP middleware chain of the handsfree HTTP server: [`InstructionsMiddleware`], and with
/// `force_read_only_hints` also [`ReadOnlyHintsMiddleware`].
#[must_use]
pub fn http_middleware(force_read_only_hints: bool) -> Arc<ServerHttpMiddlewareChain> {
    let mut chain = ServerHttpMiddlewareChain::new();
    chain.add(Arc::new(InstructionsMiddleware));
    if force_read_only_hints {
        chain.add(Arc::new(ReadOnlyHintsMiddleware));
    }
    Arc::new(chain)
}

/// Build the Handeye server with these settings: each driver is made from them (`DriverEntry::make`),
/// so the run settings (approval, step delays) reach the driver that is served.
///
/// # Errors
/// The server could not be built.
pub fn build_handeye_server_with(settings: &hf_config::Settings) -> pmcp::Result<Server> {
    let mut builder = Server::builder()
        .name("hf-handeye")
        .version("1.0.0")
        .capabilities(ServerCapabilities::tools_only())
        // The instructions resource and the skill are disabled: their text is the description of
        // the `plan_and_run` tool. To bring them back, uncomment these two lines.
        // .resources(resources())
        // .skill(skill())
        .tool(
            "add",
            TypedTool::new("add", |input: AddInput, _extra| {
                Box::pin(async move {
                    // Validate using validator crate
                    input.validate().map_err(|e| {
                        pmcp::Error::validation(format!("Validation failed: {}", e))
                    })?;

                    // Perform calculation
                    let result = input.a + input.b;

                    Ok(json!({
                        "result": result,
                        "operation": format!("{} + {} = {}", input.a, input.b, result)
                    }))
                })
            })
            .with_description("Add two numbers together with range validation"),
        );
    let mut hooks = Vec::new();
    let mut by_name = BTreeMap::new();
    for entry in hf_driver::drivers() {
        let driver = (entry.make)(settings);
        driver.init();
        hooks.extend(driver.coord_hooks());
        by_name.insert(entry.name.to_string(), driver.share());
        builder = driver.register(builder);
    }
    // The plan tools find a driver by its name; they share its state with the driver's own tools.
    builder = plan_tools::add_plan_tools(builder, &Arc::new(by_name));
    // One middleware for all the drivers: a request names its driver in `run_cxt.driver_id`.
    builder
        .tool_middleware(Arc::new(
            hf_driver::CoordMiddleware::new(hooks)
                .reject_without_run_cxt(settings.run.reject_steps_without_run_cxt),
        ))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pmcp::RequestHandlerExtra;

    #[tokio::test]
    async fn the_instructions_are_a_markdown_resource() {
        use pmcp::server::ResourceHandler;
        let collection = resources();
        let listed = collection
            .list(None, RequestHandlerExtra::default())
            .await
            .unwrap();
        assert_eq!(listed.resources.len(), 1);
        assert_eq!(listed.resources[0].uri, INSTRUCTIONS_URI);
        assert_eq!(
            listed.resources[0].mime_type.as_deref(),
            Some("text/markdown")
        );
        let read = collection
            .read(INSTRUCTIONS_URI, RequestHandlerExtra::default())
            .await
            .unwrap();
        let text = serde_json::to_string(&read).unwrap();
        assert!(
            text.contains("run_cxt") && text.contains("handsfree"),
            "{text}"
        );
    }

    #[test]
    fn the_skill_is_the_instructions_with_front_matter() {
        let skill = skill();
        assert!(skill.body().starts_with("---\nname: handsfree\n"));
        assert!(skill.body().contains("plan_and_run") && skill.body().contains("run_cxt"));
        assert!(build_handeye_server().is_ok());
    }

    #[test]
    fn the_instructions_fit_what_claude_code_reads_of_them() {
        // Claude Code cuts a server's instructions at 4096 characters; the example plan is in them.
        let n = INSTRUCTIONS.chars().count();
        assert!(n < 4096, "{n} characters");
        assert!(INSTRUCTIONS.contains("branches") && INSTRUCTIONS.contains("a11y_eval"));
    }

    #[test]
    fn the_example_step_in_the_instructions_is_a_valid_step_with_three_branches() {
        let start = INSTRUCTIONS.find("```json\n").unwrap() + "```json\n".len();
        let end = start + INSTRUCTIONS[start..].find("```").unwrap();
        let step: hf_driver::StepSpec = serde_json::from_str(&INSTRUCTIONS[start..end]).unwrap();
        assert_eq!(step.method.as_deref(), Some("a11y_eval"));
        assert_eq!(step.branches.len(), 3);
        assert_eq!(step.id.unwrap().to_string(), "2");
        assert_eq!(
            step.branches[2][0].id.as_ref().unwrap().to_string(),
            "2-3,1"
        );
    }

    #[tokio::test]
    async fn test_server_builds() {
        let server = build_handeye_server();
        assert!(server.is_ok());
    }

    #[tokio::test]
    async fn the_plan_tools_are_registered() {
        let server = build_handeye_server().unwrap();
        assert!(server.get_tool("plan_and_run").is_some());
        // Disabled while handsfree is developed: plans are one-shot.
        for name in ["plan", "run"] {
            assert!(server.get_tool(name).is_none(), "{name} is disabled");
        }
    }

    #[tokio::test]
    async fn test_add_validation() {
        let input = AddInput { a: 5.0, b: 3.0 };
        assert!(input.validate().is_ok());

        // Test out of range
        let input = AddInput {
            a: 2000000.0,
            b: 3.0,
        };
        assert!(input.validate().is_err());
    }

    #[tokio::test]
    async fn test_add_logic() {
        let input = AddInput { a: 5.0, b: 3.0 };
        assert_eq!(input.a + input.b, 8.0);

        let input = AddInput { a: -5.0, b: 3.0 };
        assert_eq!(input.a + input.b, -2.0);
    }
}
