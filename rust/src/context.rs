/**
 * Conversation context management.
 *
 * SRP (Single Responsibility Principle):
 * - This struct has ONE job: manage conversation history
 * - It's just a wrapper around a Vec of messages that creates the "conversation illusion"
 */

use serde_json::{json, Value};

/**
 * SRP: Manages conversation history
 *
 * The "context window" is just a list of messages.
 * The LLM is stateless - we create the illusion of memory
 * by replaying the full history with each call.
 */
pub struct ConversationContext {
    messages: Vec<Value>,
}

impl ConversationContext {
    /// Create a new conversation context
    pub fn new() -> Self {
        Self {
            messages: Vec::new(),
        }
    }

    /// Add a user message
    pub fn add_user_message(&mut self, content: &str) {
        self.messages.push(json!({
            "role": "user",
            "content": content
        }));
    }

    /// Add an assistant message
    pub fn add_assistant_message(&mut self, message: Value) {
        self.messages.push(message);
    }

    /// Add a tool execution result
    pub fn add_tool_result(&mut self, tool_call_id: &str, _name: &str, content: &str) {
        self.messages.push(json!({
            "role": "tool",
            "tool_call_id": tool_call_id,
            "content": content
        }));
    }

    /// Get all messages
    pub fn get_messages(&self) -> &[Value] {
        &self.messages
    }
}

impl Default for ConversationContext {
    fn default() -> Self {
        Self::new()
    }
}
