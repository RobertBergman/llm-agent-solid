/**
 * Agent runner - handles the interactive loop.
 *
 * SRP (Single Responsibility Principle):
 * - This class has ONE job: handle user interaction
 * - It doesn't know about LLMs, tools, or contexts
 * - It just asks for input and displays output
 */

import * as readline from 'readline';
import type { Agent } from './agent.js';

/**
 * SRP: Handles ONLY the interactive loop
 */
export class AgentRunner {
  constructor(private agent: Agent) {}

  /** Main conversation loop */
  async run(): Promise<void> {
    console.log('Simple Agent (type "quit" to exit)');
    console.log('='.repeat(50));

    const rl = readline.createInterface({
      input: process.stdin,
      output: process.stdout,
    });

    const question = (prompt: string): Promise<string> => {
      return new Promise((resolve) => {
        rl.question(prompt, resolve);
      });
    };

    try {
      while (true) {
        const userInput = await question('\n> ');

        if (['quit', 'exit', 'q'].includes(userInput.toLowerCase())) {
          console.log('Goodbye!');
          break;
        }

        if (!userInput.trim()) {
          continue;
        }

        try {
          const result = await this.agent.process(userInput);
          console.log(`\n>>> ${result}`);
        } catch (error) {
          console.error(
            `\nError: ${error instanceof Error ? error.message : String(error)}`
          );
        }
      }
    } finally {
      rl.close();
    }
  }
}
