/**
 * Simple LLM Agent with SOLID Principles - Rust Edition
 *
 * Entry point - demonstrates dependency injection and composition.
 *
 * This file shows how easy it is to:
 * 1. Choose an LLM provider (just swap one line!)
 * 2. Register tools (just add to the list!)
 * 3. Compose the agent (inject dependencies)
 * 4. Run it!
 *
 * The entire codebase is organized by responsibility:
 * - protocols.rs: Trait definitions
 * - tools.rs: Tool implementations
 * - tool_registry.rs: Tool management
 * - context.rs: Conversation history
 * - llm_clients.rs: LLM provider implementations
 * - tool_executor.rs: Tool execution logic
 * - agent.rs: Core agent loop
 * - runner.rs: User interaction
 * - main.rs: Dependency injection & composition
 */

mod agent;
mod context;
mod llm_clients;
mod protocols;
mod runner;
mod tool_executor;
mod tool_registry;
mod tools;

use agent::Agent;
use context::ConversationContext;
use llm_clients::OpenRouterClient;
use runner::AgentRunner;
use std::sync::Arc;
use tool_registry::ToolRegistry;
use tools::PingTool;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load environment variables from .env file
    dotenv::dotenv().ok();

    // Compose the agent with dependency injection.
    //
    // This is where SOLID principles shine:
    // - Want a different LLM? Change one line.
    // - Want different tools? Add to registry.
    // - Everything is modular and testable.

    // ===== Choose your LLM provider =====
    // Thanks to DIP, these are completely interchangeable!

    // Option 1: OpenAI
    // let llm_client = OpenAIClient::new("gpt-4o-mini");

    // Option 2: OpenRouter (free models available!)
    let llm_client = OpenRouterClient::new("minimax/minimax-m2:free");

    // Option 3: Add your own!
    // Just create a struct that implements the LLMClient trait

    // ===== Set up dependencies =====
    let mut context = ConversationContext::new();
    let mut tool_registry = ToolRegistry::new();

    // ===== Register tools =====
    // Thanks to OCP, adding tools is trivial!
    tool_registry.register(Arc::new(PingTool));
    // tool_registry.register(Arc::new(TracerouteTool));  // Easy to extend!
    // tool_registry.register(Arc::new(WhoisTool));       // Just create & register!

    // ===== Compose the agent =====
    // All dependencies injected - testable and modular
    let agent = Agent::new(&llm_client, &tool_registry, &mut context);

    // ===== Run it! =====
    let mut runner = AgentRunner::new(agent);
    runner.run().await?;

    Ok(())
}
