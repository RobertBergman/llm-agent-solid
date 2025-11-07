/**
 * Simple LLM Agent with SOLID Principles - TypeScript Edition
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
 * - protocols.ts: Interface definitions
 * - tools.ts: Tool implementations
 * - toolRegistry.ts: Tool management
 * - context.ts: Conversation history
 * - llmClients.ts: LLM provider implementations
 * - toolExecutor.ts: Tool execution logic
 * - agent.ts: Core agent loop
 * - runner.ts: User interaction
 * - main.ts: Dependency injection & composition
 */

import 'dotenv/config';
import { OpenAIClient, OpenRouterClient } from './llmClients.js';
import { ConversationContext } from './context.js';
import { ToolRegistry } from './toolRegistry.js';
import { PingTool } from './tools.js';
import { Agent } from './agent.js';
import { AgentRunner } from './runner.js';

async function main() {
  /**
   * Compose the agent with dependency injection.
   *
   * This is where SOLID principles shine:
   * - Want a different LLM? Change one line.
   * - Want different tools? Add to registry.
   * - Everything is modular and testable.
   */

  // ===== Choose your LLM provider =====
  // Thanks to DIP, these are completely interchangeable!

  // Option 1: OpenAI
  // const llmClient = new OpenAIClient('gpt-4o-mini');

  // Option 2: OpenRouter (free models available!)
  const llmClient = new OpenRouterClient({
    model: 'minimax/minimax-m2:free',
    siteUrl: 'https://github.com/yourusername/my_agent', // Optional
    siteName: 'My Agent', // Optional
  });

  // Option 3: Add your own!
  // Just create a class that implements the LLMClient interface

  // ===== Set up dependencies =====
  const context = new ConversationContext();
  const toolRegistry = new ToolRegistry();

  // ===== Register tools =====
  // Thanks to OCP, adding tools is trivial!
  toolRegistry.register(new PingTool());
  // toolRegistry.register(new TracerouteTool());  // Easy to extend!
  // toolRegistry.register(new WhoisTool());       // Just create & register!

  // ===== Compose the agent =====
  // All dependencies injected - testable and modular
  const agent = new Agent(llmClient, toolRegistry, context);

  // ===== Run it! =====
  const runner = new AgentRunner(agent);
  await runner.run();
}

// Run the agent
main().catch((error) => {
  console.error('Fatal error:', error);
  process.exit(1);
});
