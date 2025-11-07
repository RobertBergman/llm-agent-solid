/**
 * Tool implementations.
 *
 * SRP (Single Responsibility Principle):
 * - Each tool class has one job and one reason to change
 * - PingTool only handles ping functionality
 *
 * OCP (Open/Closed Principle):
 * - Easy to add new tools by creating new classes
 * - No need to modify existing tool code
 */

import { exec } from 'child_process';
import { promisify } from 'util';
import { platform } from 'os';
import type { Tool } from './protocols.js';

const execAsync = promisify(exec);

/**
 * SRP: Handles ONLY ping functionality
 */
export class PingTool implements Tool {
  readonly name = 'ping';
  readonly description = 'Ping a host on the internet to check connectivity';

  readonly parameters = {
    type: 'object',
    properties: {
      host: {
        type: 'string',
        description: 'Hostname or IP address to ping',
      },
    },
    required: ['host'],
  };

  async execute(args: Record<string, unknown>): Promise<string> {
    const host = args.host as string;

    try {
      const isWindows = platform() === 'win32';
      const command = isWindows
        ? `ping -n 5 ${host}`
        : `ping -c 5 ${host}`;

      const { stdout } = await execAsync(command, {
        timeout: 10000,
      });

      return stdout;
    } catch (error) {
      return `error: ${error instanceof Error ? error.message : String(error)}`;
    }
  }
}
