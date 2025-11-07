/**
 * Tool registry for managing available tools.
 *
 * SRP (Single Responsibility Principle):
 * - This class has ONE job: manage tool registration and lookup
 */

import type { ChatCompletionTool } from 'openai/resources/chat/completions';
import type { Tool } from './protocols.js';

/**
 * SRP: Manages tool registration and lookup
 */
export class ToolRegistry {
  private tools: Map<string, Tool> = new Map();

  /** Register a tool */
  register(tool: Tool): void {
    this.tools.set(tool.name, tool);
  }

  /** Get a tool by name */
  get(name: string): Tool | undefined {
    return this.tools.get(name);
  }

  /** Convert tools to OpenAI format */
  getOpenAITools(): ChatCompletionTool[] {
    return Array.from(this.tools.values()).map((tool) => ({
      type: 'function' as const,
      function: {
        name: tool.name,
        description: tool.description,
        parameters: tool.parameters,
      },
    }));
  }
}
