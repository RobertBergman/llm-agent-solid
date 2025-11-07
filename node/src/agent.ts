/**
 * Core agent implementation.
 *
 * DIP (Dependency Inversion Principle):
 * - Agent depends on abstractions (LLMClient interface, ToolRegistry, ConversationContext)
 * - NOT on concrete implementations (OpenAIClient, PingTool, etc.)
 * - All dependencies are injected at construction time
 *
 * This is the heart of the agent - just an LLM + Loop + Tools
 */

import type { LLMClient } from './protocols.js';
import type { ToolRegistry } from './toolRegistry.js';
import type { ConversationContext } from './context.js';
import { ToolExecutor } from './toolExecutor.js';

/**
 * DIP: Depends on abstractions (ToolRegistry, LLMClient, ConversationContext)
 * not concrete implementations
 *
 * The agent is deceptively simple:
 * 1. Send user message + context to LLM
 * 2. If LLM wants to use tools, execute them
 * 3. Loop back until LLM returns final answer
 */
export class Agent {
  private executor: ToolExecutor;

  constructor(
    private llm: LLMClient,
    private registry: ToolRegistry,
    private context: ConversationContext
  ) {
    this.executor = new ToolExecutor(registry);
  }

  /**
   * Process a single user input through the agent loop.
   * The LLM decides when to use tools!
   */
  async process(userInput: string): Promise<string> {
    this.context.addUserMessage(userInput);

    while (true) {
      const response = await this.llm.complete(
        this.context.getMessages(),
        this.registry.getOpenAITools()
      );

      const message = response.choices[0].message;
      this.context.addAssistantMessage(message);

      if (message.tool_calls && message.tool_calls.length > 0) {
        // Execute each tool call
        for (const toolCall of message.tool_calls) {
          const result = await this.executor.execute(toolCall);
          this.context.addToolResult(
            result.toolCallId,
            result.name,
            result.content
          );
        }
        // Loop back to get final answer
        continue;
      } else {
        return message.content || '';
      }
    }
  }
}
