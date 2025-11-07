# Simple LLM Agent - SOLID Principles Demo

> **Agents are just: LLM + Loop + Tools**

A minimal implementation demonstrating that building LLM agents is simple, and that SOLID principles make them maintainable and extensible.

Available in **Python**, **TypeScript/Node.js**, and **Rust** to show that these concepts are truly language-agnostic!

## 🎯 Key Insights

### Agents Are Simple

- **Context window** = Just a list of messages
- **Stateless LLM** = We create the illusion of memory
- **Tools** = Functions the LLM can request to execute
- **Agent loop** = Send → Get tool calls → Execute → Repeat

The core agent is ~30 lines of code in all three languages!

### SOLID Principles Work

Following SOLID principles makes the codebase:
- ✅ **Easy to extend** - Add tools/LLMs without modifying existing code
- ✅ **Easy to test** - Mock any dependency independently
- ✅ **Easy to understand** - Each file has one clear purpose
- ✅ **Easy to maintain** - Clear separation of concerns

## 📁 Project Structure

```
my_agent/
├── python/          # Python implementation
│   ├── protocols.py
│   ├── tools.py
│   ├── tool_registry.py
│   ├── context.py
│   ├── llm_clients.py
│   ├── tool_executor.py
│   ├── agent.py
│   ├── runner.py
│   └── main.py
│
├── node/            # TypeScript implementation
│   └── src/
│       ├── protocols.ts
│       ├── tools.ts
│       ├── toolRegistry.ts
│       ├── context.ts
│       ├── llmClients.ts
│       ├── toolExecutor.ts
│       ├── agent.ts
│       ├── runner.ts
│       └── main.ts
│
└── rust/            # Rust implementation
    └── src/
        ├── protocols.rs
        ├── tools.rs
        ├── tool_registry.rs
        ├── context.rs
        ├── llm_clients.rs
        ├── tool_executor.rs
        ├── agent.rs
        ├── runner.rs
        └── main.rs
```

## 🚀 Quick Start

### Python Version

```bash
cd python

# Install dependencies
pip install -r requirements.txt

# Set up environment
cp .env.example .env
# Edit .env and add your OPENROUTER_API_KEY

# Run the agent
python main.py
```

[📖 Python Documentation](python/README.md)

### TypeScript Version

```bash
cd node

# Install dependencies
npm install

# Set up environment
cp .env.example .env
# Edit .env and add your OPENROUTER_API_KEY

# Run the agent
npm run dev
```

[📖 TypeScript Documentation](node/README.md)

### Rust Version

```bash
cd rust

# Set up environment
cp .env.example .env
# Edit .env and add your OPENROUTER_API_KEY

# Build and run
cargo run
```

[📖 Rust Documentation](rust/README.md)

## 💡 Which Version Should I Use?

### Choose Python if:
- 🐍 You prefer Python's simplicity and dynamic typing
- 🔬 You're doing data science or ML work
- 📦 You want simpler dependency management
- 🎓 You're learning about agents

### Choose TypeScript if:
- 🔒 You want compile-time type safety
- 🏢 You're building production applications
- 💻 Your team uses JavaScript/Node.js
- 🛠️ You want better IDE support

### Choose Rust if:
- 🛡️ You need memory safety guarantees
- ⚡ Performance is critical
- 🚀 You want zero-cost abstractions
- 🔧 You're building systems-level tools
- 🦀 You love Rust!

### All three versions:
- Follow identical SOLID principles
- Have the same architecture and file structure
- Support OpenAI and OpenRouter
- Include the same tools and features
- Are equally simple (~300 lines each)

## 🏗️ Architecture

### SOLID Principles Applied

#### 1. Single Responsibility Principle (SRP)
Each class/file has ONE job:
- `protocols` - Define interfaces
- `tools` - Implement specific tools
- `tool_registry` - Manage tool registration
- `context` - Store conversation history
- `llm_clients` - Call LLM APIs
- `tool_executor` - Execute tool calls
- `agent` - Orchestrate the main loop
- `runner` - Handle user interaction
- `main` - Compose everything

#### 2. Open/Closed Principle (OCP)
- **Open for extension**: Add new tools or LLM providers
- **Closed for modification**: No need to change existing code

```python
# Add a new tool - no existing code changes!
class WhoisTool:
    # Implementation...

tool_registry.register(WhoisTool())
```

#### 3. Liskov Substitution Principle (LSP)
- All tools are interchangeable through the `Tool` protocol/interface
- All LLM clients are interchangeable through the `LLMClient` protocol/interface

#### 4. Interface Segregation Principle (ISP)
- Minimal interfaces with only necessary methods
- Tools: `name`, `description`, `parameters`, `execute`
- LLM Clients: `complete`

#### 5. Dependency Inversion Principle (DIP)
- `Agent` depends on abstractions (protocols/interfaces)
- NOT on concrete implementations
- Dependencies injected at composition time

```python
# Agent only knows about interfaces
agent = Agent(llm_client, tool_registry, context)
# Swap implementations without touching Agent!
```

## 🔧 Extending the System

### Adding a New Tool

1. Create tool class (implements `Tool` interface)
2. Register in `main`
3. Done! No other files change

### Adding a New LLM Provider

1. Create client class (implements `LLMClient` interface)
2. Use in `main`
3. Done! No other files change

### The Power of SOLID

All extensions require **zero modifications** to existing code:
- `agent.py/.ts/.rs` - unchanged
- `context.py/.ts/.rs` - unchanged
- `tool_executor.py/.ts/.rs` - unchanged
- Everything works through interfaces/traits!

## 🎓 What You'll Learn

1. **Agents are simple** - No magic, just loops and API calls
2. **SOLID works** - Real-world benefits for maintainability
3. **Dependency Injection** - Flexible, testable code composition
4. **Context Engineering** - Managing the "conversation illusion"
5. **Tool Design** - How LLMs use external capabilities
6. **Language Agnostic** - Same principles work everywhere

## 📊 Side-by-Side Comparison

| Feature | Python | TypeScript | Rust |
|---------|--------|------------|------|
| **Type Safety** | Runtime (Protocol) | Compile-time (Interface) | Compile-time (Trait) |
| **Memory Safety** | Garbage Collected | Garbage Collected | Ownership System |
| **Performance** | Slow | Fast | Fastest |
| **Syntax** | Simplest | Moderate | Complex |
| **IDE Support** | Good | Excellent | Excellent |
| **Ecosystem** | ML/AI focused | Full-stack JS/TS | Systems/Performance |
| **Learning Curve** | Easiest | Moderate | Steepest |
| **Production Ready** | ✅ | ✅ | ✅ |
| **Lines of Code** | ~300 | ~320 | ~350 |
| **Dependencies** | 2 | 2 | 5 |
| **Concurrency** | asyncio | Promises/async | Tokio/async |

## 🔥 Example Usage

```
> describe our connectivity to google

Tool call: ping {'host': 'google.com'}
Tool call: ping {'host': 'www.google.com'}
Tool call: ping {'host': '8.8.8.8'}

>>> Here's a quick snapshot of connectivity to Google:
- DNS resolution: Working (google.com resolved successfully).
- Reachability: 0% packet loss to all tested endpoints.
- Latency:
  - 8.8.8.8: avg ~10 ms (8.5–14.4 ms), very stable.
  - www.google.com: avg ~31 ms (28.5–36.0 ms), stable.
- Overall: Healthy connectivity with low latency!
```

**Notice**: We never told the LLM to ping multiple endpoints. It figured that out on its own!

## 🎯 Philosophy

This project demonstrates that:

1. **Agents are accessible** - You don't need complex frameworks
2. **SOLID principles matter** - They make code extensible and maintainable
3. **Language is a choice** - Same architecture works in Python, TypeScript, and Rust
4. **Understanding > Frameworks** - Build your own, understand how it works

## 📚 Resources

- [Python Documentation](python/README.md)
- [TypeScript Documentation](node/README.md)
- [Rust Documentation](rust/README.md)
- [Python Architecture Guide](python/STRUCTURE.md)
- [Thomas Ptacek's Blog Post](https://fly.io/blog/agents-are-mostly-loops/) - Original inspiration

## 🛠️ Available Tools

All three versions include:
- **PingTool** - Network connectivity testing

Easy to add:
- **WhoisTool** - Domain registration lookup
- **TracerouteTool** - Network path tracing
- **BashTool** - Execute shell commands (be careful!)
- **FileReadTool** - Read file contents
- Anything you can imagine!

## 🔌 Supported LLM Providers

All three versions support:
- **OpenAI** - GPT-4, GPT-3.5, etc.
- **OpenRouter** - 100+ models, many free!

Easy to add:
- **Anthropic Claude**
- **Ollama** (local models)
- **Azure OpenAI**
- Any OpenAI-compatible API

## 🚀 Next Steps

1. **Pick a version** - Python or TypeScript
2. **Follow the quickstart** - Get it running in 2 minutes
3. **Try the examples** - See the agent in action
4. **Add a tool** - Experience how easy extension is
5. **Swap the LLM** - See dependency inversion in practice
6. **Build something cool** - It's your light saber now!

## 📖 Credits

Inspired by [Thomas Ptacek's blog post](https://fly.io/blog/agents-are-mostly-loops/): "Agents are mostly loops, context windows and tools"

## 📄 License

MIT - Build whatever you want!

---

**Build your own light saber. Give it 19 spinning blades if you like.** 🚀
