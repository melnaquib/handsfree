//! Handeye MCP Server Core
//!
//! This crate contains the business logic for the handeye server.

mod plan_tools;
mod types;

use hf_driver_a11y as _;
use pmcp::types::capabilities::ServerCapabilities;
use pmcp::{Server, TypedTool};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;
use types::*;
use validator::Validate;

/// Build the Handeye server
///
/// Each registered driver is made and initialised here, and its middleware is added to the
/// builder: a server cannot take one after `build()`.
pub fn build_handeye_server() -> pmcp::Result<Server> {
    let mut builder = Server::builder()
        .name("hf-handeye")
        .version("1.0.0")
        .capabilities(ServerCapabilities::tools_only())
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
        let driver = (entry.make)();
        driver.init();
        hooks.extend(driver.coord_hooks());
        by_name.insert(entry.name.to_string(), driver.share());
        builder = driver.register(builder);
    }
    // The plan tools find a driver by its name; they share its state with the driver's own tools.
    builder = plan_tools::add_plan_tools(builder, &Arc::new(by_name));
    // One middleware for all the drivers: a request names its driver in `run_cxt.driver_id`.
    builder
        .tool_middleware(Arc::new(hf_driver::CoordMiddleware::new(hooks)))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_server_builds() {
        let server = build_handeye_server();
        assert!(server.is_ok());
    }

    #[tokio::test]
    async fn the_plan_tools_are_registered() {
        let server = build_handeye_server().unwrap();
        for name in ["plan", "run", "plan_and_run"] {
            assert!(server.get_tool(name).is_some(), "{name}");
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
