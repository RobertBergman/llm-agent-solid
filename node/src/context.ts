/**
 * Conversation context management.
 *
 * SRP (Single Responsibility Principle):
 * - This class has ONE job: manage conversation history
 * - It's just a wrapper around a list of messages that creates the "conversation illusion"
 */

import type { ChatCompletionMessageParam } from 'openai/resources/chat/completions';

/**
 * SRP: Manages conversation history
 *
 * The "context window" is just a list of messages.
 * The LLM is stateless - we create the illusion of memory
 * by replaying the full history with each call.
 */
export class ConversationContext {
  private messages: ChatCompletionMessageParam[] = [];

  /** Add a user message */
  addUserMessage(content: string): void {
    this.messages.push({ role: 'user', content });
  }

  /** Add an assistant message */
  addAssistantMessage(message: ChatCompletionMessageParam): void {
    this.messages.push(message);
  }

  /** Add a tool execution result */
  addToolResult(toolCallId: string, name: string, content: string): void {
    this.messages.push({
      role: 'tool',
      tool_call_id: toolCallId,
      content,
    });
  }

  /** Get all messages */
  getMessages(): ChatCompletionMessageParam[] {
    return this.messages;
  }
}
