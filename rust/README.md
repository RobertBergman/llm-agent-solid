# Simple LLM Agent - Rust Edition

A minimal implementation of an LLM agent demonstrating that agents are just: **LLM + Loop + Tools**

Built following SOLID principles for maintainability and extensibility.

## Project Structure

Each file has a single responsibility, making the codebase easy to understand and extend:

```
rust/
├── src/
│   ├── protocols.rs        # Trait definitions (ISP)
│   ├── tools.rs           # Tool implementations (SRP, OCP)
│   ├── tool_registry.rs   # Tool management (SRP)
│   ├── context.rs         # Conversation history (SRP)
│   ├── llm_clients.rs     # LLM provider implementations (SRP, DIP)
│   ├── tool_executor.rs   # Tool execution logic (SRP, OCP)
│   ├── agent.rs           # Core agent loop (DIP)
│   ├── runner.rs          # User interaction (SRP)
│   └── main.rs            # Dependency injection & composition
├── Cargo.toml
└── .env.example
```

**Why this structure?**
- **Easy to find things** - Each component has its own file
- **Easy to test** - Mock any dependency by file
- **Easy to extend** - Add new tools/providers without touching core code
- **Easy to understand** - Clear separation of concerns

## Architecture

### SOLID Principles Applied

1. **Single Responsibility Principle (SRP)**
   - Each file/struct has ONE job
   - [protocols.rs](src/protocols.rs) - Define traits
   - [tools.rs](src/tools.rs) - Implement tools
   - [tool_registry.rs](src/tool_registry.rs) - Manage tool registration
   - [context.rs](src/context.rs) - Store conversation history
   - [llm_clients.rs](src/llm_clients.rs) - Call LLM APIs
   - [tool_executor.rs](src/tool_executor.rs) - Execute tool calls
   - [agent.rs](src/agent.rs) - Orchestrate the agent loop
   - [runner.rs](src/runner.rs) - Handle user interaction
   - [main.rs](src/main.rs) - Compose dependencies

2. **Open/Closed Principle (OCP)**
   - Add new tools → Create struct in [tools.rs](src/tools.rs), register in [main.rs](src/main.rs)
   - Add new LLM → Create struct in [llm_clients.rs](src/llm_clients.rs), use in [main.rs](src/main.rs)
   - No need to modify existing code!

3. **Liskov Substitution Principle (LSP)**
   - All tools interchangeable through `Tool` trait
   - All LLM clients interchangeable through `LLMClient` trait

4. **Interface Segregation Principle (ISP)**
   - Minimal traits in [protocols.rs](src/protocols.rs)
   - Tools only implement: `name`, `description`, `parameters`, `execute`
   - LLM clients only implement: `complete`

5. **Dependency Inversion Principle (DIP)**
   - [agent.rs](src/agent.rs) depends on abstractions (traits)
   - NOT on concrete implementations
   - Dependencies injected in [main.rs](src/main.rs)

## Setup

1. Install Rust (if you haven't already):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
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

3. Choose your LLM provider in [src/main.rs](src/main.rs):
   ```rust
   // OpenAI
   let llm_client = OpenAIClient::new("gpt-4o-mini");

   // OR OpenRouter (loads OPENROUTER_API_KEY from .env automatically)
   let llm_client = OpenRouterClient::new("minimax/minimax-m2:free");
   ```

4. Build and run the agent:

```bash
# Development build and run
cargo run

# Or optimized release build
cargo build --release
./target/release/llm_agent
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

**Step 1**: Add tool struct to [src/tools.rs](src/tools.rs):
```rust
use crate::protocols::Tool;
use async_trait::async_trait;

pub struct WhoisTool;

#[async_trait]
impl Tool for WhoisTool {
    fn name(&self) -> &str {
        "whois"
    }

    fn description(&self) -> &str {
        "Look up domain registration information"
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "domain": {
                    "type": "string",
                    "description": "Domain name to look up",
                },
            },
            "required": ["domain"]
        })
    }

    async fn execute(&self, args: HashMap<String, Value>) -> anyhow::Result<String> {
        let domain = args.get("domain")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing domain"))?;

        let output = Command::new("whois")
            .arg(domain)
            .output()
            .await?;

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }
}
```

**Step 2**: Register in [src/main.rs](src/main.rs):
```rust
use tools::{PingTool, WhoisTool};  // Add import

tool_registry.register(Arc::new(PingTool));
tool_registry.register(Arc::new(WhoisTool));    // Register it!
```

That's it! The LLM will automatically learn about your new tool.

### Adding New LLM Providers

**Step 1**: Add client struct to [src/llm_clients.rs](src/llm_clients.rs):
```rust
use crate::protocols::LLMClient;
use async_trait::async_trait;

pub struct AnthropicClient {
    // Implementation...
}

#[async_trait]
impl LLMClient for AnthropicClient {
    async fn complete(
        &self,
        messages: Vec<Value>,
        tools: Vec<Value>,
    ) -> anyhow::Result<Value> {
        // Implement Anthropic API call
        // Convert messages/tools to Anthropic format
        // Return response in expected format
    }
}
```

**Step 2**: Use in [src/main.rs](src/main.rs):
```rust
let llm_client = AnthropicClient::new();  // Use it!
```

Zero changes to [agent.rs](src/agent.rs), [context.rs](src/context.rs), or any other files!

## Key Concepts

### The "Context Window" is Just a Vec
The conversation history is stored in `ConversationContext` as a simple vector of message values. Multi-turn conversations work by replaying the entire history with each LLM call.

### The LLM is Stateless
The LLM doesn't remember anything. We create the illusion of memory by sending the full conversation history each time.

### Tools are Just Traits
The LLM can't actually execute anything. When it decides a tool is needed, it returns a structured response that our Rust code executes.

### The Agent Loop
1. User sends a message
2. Call LLM with conversation history + available tools
3. If LLM returns tool calls:
   - Execute the tools
   - Add results to conversation history
   - Go back to step 2
4. Return final response to user

## Architecture Benefits

- **Memory Safe**: Rust's ownership system prevents memory bugs at compile time
- **Testable**: Each component can be tested in isolation
- **Extensible**: Add new tools/providers without modifying existing code
- **Maintainable**: Clear responsibilities and dependencies
- **Flexible**: Easy to swap implementations (e.g., different LLM providers)
- **Type Safe**: Strong type system catches errors at compile time
- **Concurrent**: Built on Tokio for async/await support
- **Fast**: Zero-cost abstractions and optimized release builds

## Rust Advantages

- 🛡️ **Memory Safety** - No segfaults, no data races
- ⚡ **Performance** - As fast as C/C++
- 🔒 **Type Safety** - Catch errors at compile time
- 🚀 **Concurrency** - Fearless async/await with Tokio
- 📦 **Cargo** - Excellent package manager
- 🎯 **Zero Cost** - Abstractions compile to optimal code

## Comparison with Python and TypeScript

All three implementations follow identical SOLID principles and architecture:
- Same file structure and responsibilities
- Same trait/interface definitions
- Same dependency injection pattern
- Same agent loop logic

The main differences:
- **Python**: Dynamic typing, simplest syntax, great for prototyping
- **TypeScript**: Static typing, excellent IDE support, JavaScript ecosystem
- **Rust**: Systems-level performance, memory safety, zero-cost abstractions

Choose based on your needs:
- **Python** for quick development and ML/AI integration
- **TypeScript** for full-stack JavaScript/web applications
- **Rust** for performance-critical systems and memory safety

## Credits

Inspired by Thomas Ptacek's blog post: ["Agents are mostly loops, context windows and tools"](https://fly.io/blog/agents-are-mostly-loops/)
