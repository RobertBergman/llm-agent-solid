/**
 * Tool execution logic.
 *
 * SRP (Single Responsibility Principle):
 * - This struct has ONE job: execute tool calls from the LLM
 *
 * OCP (Open/Closed Principle):
 * - Can add new tools without modifying this struct
 * - Just register them in the ToolRegistry
 */

use crate::tool_registry::ToolRegistry;
use serde_json::{json, Value};
use std::collections::HashMap;

/**
 * OCP: Can add new tools without modifying this struct
 */
pub struct ToolExecutor<'a> {
    registry: &'a ToolRegistry,
}

impl<'a> ToolExecutor<'a> {
    /// Create a new tool executor
    pub fn new(registry: &'a ToolRegistry) -> Self {
        Self { registry }
    }

    /// Execute a tool call
    pub async fn execute(&self, tool_call: &Value) -> anyhow::Result<Value> {
        let function_name = tool_call["function"]["name"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing function name"))?;

        let function_args: HashMap<String, Value> =
            serde_json::from_value(tool_call["function"]["arguments"].clone())?;

        println!("Tool call: {} {:?}", function_name, function_args);

        let tool = self
            .registry
            .get(function_name)
            .ok_or_else(|| anyhow::anyhow!("Unknown function: {}", function_name))?;

        let result = tool.execute(function_args).await?;

        Ok(json!({
            "tool_call_id": tool_call["id"],
            "role": "tool",
            "name": function_name,
            "content": result
        }))
    }
}
