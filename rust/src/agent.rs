/**
 * Core agent implementation.
 *
 * DIP (Dependency Inversion Principle):
 * - Agent depends on abstractions (LLMClient trait, ToolRegistry, ConversationContext)
 * - NOT on concrete implementations (OpenAIClient, PingTool, etc.)
 * - All dependencies are injected at construction time
 *
 * This is the heart of the agent - just an LLM + Loop + Tools
 */

use crate::context::ConversationContext;
use crate::protocols::LLMClient;
use crate::tool_executor::ToolExecutor;
use crate::tool_registry::ToolRegistry;

/**
 * DIP: Depends on abstractions (ToolRegistry, LLMClient, ConversationContext)
 * not concrete implementations
 *
 * The agent is deceptively simple:
 * 1. Send user message + context to LLM
 * 2. If LLM wants to use tools, execute them
 * 3. Loop back until LLM returns final answer
 */
pub struct Agent<'a> {
    llm: &'a dyn LLMClient,
    registry: &'a ToolRegistry,
    context: &'a mut ConversationContext,
}

impl<'a> Agent<'a> {
    /// Create a new agent
    pub fn new(
        llm: &'a dyn LLMClient,
        registry: &'a ToolRegistry,
        context: &'a mut ConversationContext,
    ) -> Self {
        Self {
            llm,
            registry,
            context,
        }
    }

    /// Process a single user input through the agent loop.
    /// The LLM decides when to use tools!
    pub async fn process(&mut self, user_input: &str) -> anyhow::Result<String> {
        self.context.add_user_message(user_input);

        loop {
            let response = self
                .llm
                .complete(
                    self.context.get_messages().to_vec(),
                    self.registry.get_openai_tools(),
                )
                .await?;

            let message = &response["choices"][0]["message"];
            self.context.add_assistant_message(message.clone());

            // Check if there are tool calls
            if let Some(tool_calls) = message.get("tool_calls") {
                if let Some(tool_calls_array) = tool_calls.as_array() {
                    if !tool_calls_array.is_empty() {
                        // Execute each tool call
                        let executor = ToolExecutor::new(self.registry);

                        for tool_call in tool_calls_array {
                            let result = executor.execute(tool_call).await?;

                            self.context.add_tool_result(
                                result["tool_call_id"].as_str().unwrap(),
                                result["name"].as_str().unwrap(),
                                result["content"].as_str().unwrap(),
                            );
                        }

                        // Loop back to get final answer
                        continue;
                    }
                }
            }

            // No tool calls - return final response
            return Ok(message["content"]
                .as_str()
                .unwrap_or("")
                .to_string());
        }
    }
}
