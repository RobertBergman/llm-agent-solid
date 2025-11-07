# Simple LLM Agent - TypeScript Edition

A minimal implementation of an LLM agent demonstrating that agents are just: **LLM + Loop + Tools**

Built following SOLID principles for maintainability and extensibility.

## Project Structure

Each file has a single responsibility, making the codebase easy to understand and extend:

```
node/
├── src/
│   ├── protocols.ts         # Interface definitions (ISP)
│   ├── tools.ts            # Tool implementations (SRP, OCP)
│   ├── toolRegistry.ts     # Tool management (SRP)
│   ├── context.ts          # Conversation history (SRP)
│   ├── llmClients.ts       # LLM provider implementations (SRP, DIP)
│   ├── toolExecutor.ts     # Tool execution logic (SRP, OCP)
│   ├── agent.ts            # Core agent loop (DIP)
│   ├── runner.ts           # User interaction (SRP)
│   └── main.ts             # Dependency injection & composition
├── package.json
└── tsconfig.json
```

**Why this structure?**
- **Easy to find things** - Each component has its own file
- **Easy to test** - Mock any dependency by file
- **Easy to extend** - Add new tools/providers without touching core code
- **Easy to understand** - Clear separation of concerns

## Architecture

### SOLID Principles Applied

1. **Single Responsibility Principle (SRP)**
   - Each file/class has ONE job
   - [protocols.ts](src/protocols.ts) - Define interfaces
   - [tools.ts](src/tools.ts) - Implement tools
   - [toolRegistry.ts](src/toolRegistry.ts) - Manage tool registration
   - [context.ts](src/context.ts) - Store conversation history
   - [llmClients.ts](src/llmClients.ts) - Call LLM APIs
   - [toolExecutor.ts](src/toolExecutor.ts) - Execute tool calls
   - [agent.ts](src/agent.ts) - Orchestrate the agent loop
   - [runner.ts](src/runner.ts) - Handle user interaction
   - [main.ts](src/main.ts) - Compose dependencies

2. **Open/Closed Principle (OCP)**
   - Add new tools → Create class in [tools.ts](src/tools.ts), register in [main.ts](src/main.ts)
   - Add new LLM → Create class in [llmClients.ts](src/llmClients.ts), use in [main.ts](src/main.ts)
   - No need to modify existing code!

3. **Liskov Substitution Principle (LSP)**
   - All tools interchangeable through `Tool` interface
   - All LLM clients interchangeable through `LLMClient` interface

4. **Interface Segregation Principle (ISP)**
   - Minimal interfaces in [protocols.ts](src/protocols.ts)
   - Tools only implement: `name`, `description`, `parameters`, `execute`
   - LLM clients only implement: `complete`

5. **Dependency Inversion Principle (DIP)**
   - [agent.ts](src/agent.ts) depends on abstractions (interfaces)
   - NOT on concrete implementations
   - Dependencies injected in [main.ts](src/main.ts)

## Setup

1. Install dependencies:

```bash
npm install
```

2. Set your API key:

   **Option A: Using `.env` file (Recommended)**
   ```bash
   # Copy the example file
   cp .env.example .env

   # Edit .env and add your API key:
   # OPENROUTER_API_KEY=your-key-here
   ```

   **Option B: Using environment variables**
   ```bash
   # OpenAI
   export OPENAI_API_KEY=your-api-key-here

   # OR OpenRouter (Free models available!)
   export OPENROUTER_API_KEY=your-openrouter-key-here
   ```

3. Choose your LLM provider in [src/main.ts](src/main.ts):
   ```typescript
   // OpenAI
   const llmClient = new OpenAIClient('gpt-4o-mini');

   // OR OpenRouter (loads OPENROUTER_API_KEY from .env automatically)
   const llmClient = new OpenRouterClient({
     model: 'minimax/minimax-m2:free'
   });
   ```

4. Run the agent:

```bash
# Development (with auto-reload)
npm run dev

# Or build and run
npm start

# Type check
npm run typecheck
```

## Usage

The agent will start an interactive loop. Try these examples:

```
> describe our connectivity to google
```

The LLM will automatically decide to use the ping tool and analyze the results!

```
> what can you help me with?
```

## Extending the System

### Adding New Tools

Thanks to the Open/Closed Principle, adding tools requires NO changes to existing code:

**Step 1**: Add tool class to [src/tools.ts](src/tools.ts):
```typescript
export class WhoisTool implements Tool {
  readonly name = 'whois';
  readonly description = 'Look up domain registration information';

  readonly parameters = {
    type: 'object',
    properties: {
      domain: {
        type: 'string',
        description: 'Domain name to look up',
      },
    },
    required: ['domain'],
  };

  async execute(args: Record<string, unknown>): Promise<string> {
    const domain = args.domain as string;
    const { stdout } = await execAsync(`whois ${domain}`);
    return stdout;
  }
}
```

**Step 2**: Register in [src/main.ts](src/main.ts):
```typescript
import { PingTool, WhoisTool } from './tools.js';  // Add import

toolRegistry.register(new PingTool());
toolRegistry.register(new WhoisTool());    // Register it!
```

That's it! The LLM will automatically learn about your new tool.

### Adding New LLM Providers

**Step 1**: Add client class to [src/llmClients.ts](src/llmClients.ts):
```typescript
export class AnthropicClient implements LLMClient {
  async complete(
    messages: ChatCompletionMessageParam[],
    tools: ChatCompletionTool[]
  ) {
    // Implement Anthropic API call
    // Convert messages/tools to Anthropic format
    // Return response in expected format
  }
}
```

**Step 2**: Use in [src/main.ts](src/main.ts):
```typescript
const llmClient = new AnthropicClient();  // Use it!
```

Zero changes to [agent.ts](src/agent.ts), [context.ts](src/context.ts), or any other files!

## Key Concepts

### The "Context Window" is Just a List
The conversation history is stored in `ConversationContext` as a simple array of message objects. Multi-turn conversations work by replaying the entire history with each LLM call.

### The LLM is Stateless
The LLM doesn't remember anything. We create the illusion of memory by sending the full conversation history each time.

### Tools are Just Functions
The LLM can't actually execute anything. When it decides a tool is needed, it returns a structured response that our TypeScript code executes.

### The Agent Loop
1. User sends a message
2. Call LLM with conversation history + available tools
3. If LLM returns tool calls:
   - Execute the tools
   - Add results to conversation history
   - Go back to step 2
4. Return final response to user

## Architecture Benefits

- **Testable**: Each component can be tested in isolation
- **Extensible**: Add new tools/providers without modifying existing code
- **Maintainable**: Clear responsibilities and dependencies
- **Flexible**: Easy to swap implementations (e.g., different LLM providers)
- **Type-safe**: TypeScript provides compile-time type checking

## TypeScript Advantages

- **Type Safety**: Catch errors at compile time
- **Intellisense**: Great IDE autocomplete support
- **Refactoring**: Rename symbols safely across files
- **Documentation**: Types serve as inline documentation
- **Modern JS**: Use latest JavaScript features

## Comparison with Python Version

Both implementations follow identical SOLID principles and architecture:
- Same file structure and responsibilities
- Same interface definitions (Protocol vs Interface)
- Same dependency injection pattern
- Same agent loop logic

The main differences:
- **Python**: Dynamic typing, simpler syntax
- **TypeScript**: Static typing, compile-time safety

Choose based on your preference and ecosystem!

## Credits

Inspired by Thomas Ptacek's blog post: ["Agents are mostly loops, context windows and tools"](https://fly.io/blog/agents-are-mostly-loops/)
