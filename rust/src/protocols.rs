/**
 * Protocol definitions for the agent system.
 *
 * ISP (Interface Segregation Principle):
 * - Minimal traits that define only what's necessary
 * - Tools and LLM clients only need to implement what they use
 */

use async_trait::async_trait;
use serde_json::Value;
use std::collections::HashMap;

/**
 * Tool trait - defines minimal interface for all tools
 */
#[async_trait]
pub trait Tool: Send + Sync {
    /// Tool name for registration
    fn name(&self) -> &str;

    /// What this tool does
    fn description(&self) -> &str;

    /// OpenAI function parameters schema
    fn parameters(&self) -> Value;

    /// Execute the tool with given arguments
    async fn execute(&self, args: HashMap<String, Value>) -> anyhow::Result<String>;
}

/**
 * LLM Client trait - enables swapping providers
 */
#[async_trait]
pub trait LLMClient: Send + Sync {
    /// Call the LLM API
    ///
    /// # Arguments
    /// * `messages` - Conversation messages
    /// * `tools` - Available tools
    async fn complete(
        &self,
        messages: Vec<Value>,
        tools: Vec<Value>,
    ) -> anyhow::Result<Value>;
}
