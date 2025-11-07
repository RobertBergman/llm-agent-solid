# Project Structure & Responsibilities

This document explains the purpose of each file and how they work together following SOLID principles.

## File Responsibilities

### [protocols.py](protocols.py) - Interface Definitions
**Responsibility**: Define the contracts that implementations must follow

**Contains**:
- `Tool` Protocol - Interface for all tools
- `LLMClient` Protocol - Interface for all LLM providers

**SOLID Principles**:
- **ISP**: Minimal interfaces with only necessary methods
- No concrete implementations, just contracts

**Dependencies**: None (foundation layer)

---

### [tools.py](tools.py) - Tool Implementations
**Responsibility**: Implement specific tools that the agent can use

**Contains**:
- `PingTool` - Network connectivity testing
- (Add more tools here as you extend)

**SOLID Principles**:
- **SRP**: Each tool class does ONE thing
- **OCP**: Add new tools without modifying existing ones

**Dependencies**:
- Standard library (`subprocess`)
- Implements: `Tool` protocol from [protocols.py](protocols.py)

---

### [tool_registry.py](tool_registry.py) - Tool Management
**Responsibility**: Manage tool registration and lookup

**Contains**:
- `ToolRegistry` class

**SOLID Principles**:
- **SRP**: ONLY manages tools, nothing else
- **OCP**: Works with any tool that implements the protocol

**Dependencies**:
- [protocols.py](protocols.py) for `Tool` protocol

---

### [context.py](context.py) - Conversation History
**Responsibility**: Store and manage conversation messages

**Contains**:
- `ConversationContext` class

**SOLID Principles**:
- **SRP**: ONLY manages conversation history
- The "context window" is literally just a list!

**Dependencies**: None (self-contained)

**Key Insight**: This is what creates the "conversation illusion" - the LLM is stateless, we just replay history each time.

---

### [llm_clients.py](llm_clients.py) - LLM Provider Implementations
**Responsibility**: Handle API calls to different LLM providers

**Contains**:
- `OpenAIClient` - OpenAI API integration
- `OpenRouterClient` - OpenRouter API integration
- (Add more providers as needed)

**SOLID Principles**:
- **SRP**: Each client handles ONE provider
- **DIP**: All implement `LLMClient` protocol
- **OCP**: Add new providers without modifying existing code

**Dependencies**:
- `openai` library
- Implements: `LLMClient` protocol from [protocols.py](protocols.py)

---

### [tool_executor.py](tool_executor.py) - Tool Execution Logic
**Responsibility**: Execute tool calls requested by the LLM

**Contains**:
- `ToolExecutor` class

**SOLID Principles**:
- **SRP**: ONLY executes tools, doesn't manage or implement them
- **OCP**: Works with any tool in the registry

**Dependencies**:
- [tool_registry.py](tool_registry.py) for tool lookup

**Key Insight**: The LLM can't actually execute anything - it just tells us what to run. This class bridges the gap.

---

### [agent.py](agent.py) - Core Agent Loop
**Responsibility**: Orchestrate the agent's main loop (LLM + Loop + Tools)

**Contains**:
- `Agent` class

**SOLID Principles**:
- **DIP**: Depends on protocols, not concrete implementations
- **SRP**: ONLY manages the agent loop

**Dependencies**:
- [protocols.py](protocols.py) for `LLMClient` protocol
- [tool_registry.py](tool_registry.py) for tool management
- [context.py](context.py) for conversation history
- [tool_executor.py](tool_executor.py) for executing tools

**The Loop**:
1. Send user message + context to LLM
2. If LLM requests tools → execute them → loop back
3. Otherwise → return final response

---

### [runner.py](runner.py) - User Interaction
**Responsibility**: Handle the interactive command-line interface

**Contains**:
- `AgentRunner` class

**SOLID Principles**:
- **SRP**: ONLY handles user I/O
- Doesn't know about LLMs, tools, or contexts

**Dependencies**:
- [agent.py](agent.py) for processing user input

---

### [main.py](main.py) - Composition Root
**Responsibility**: Wire everything together with dependency injection

**Contains**:
- `main()` function that composes the agent

**SOLID Principles**:
- **DIP**: Injects all dependencies
- Shows the power of composition

**This is where you**:
- Choose LLM provider (OpenAI, OpenRouter, etc.)
- Register tools (Ping, Whois, etc.)
- Compose the agent
- Run it!

**Dependencies**: Everything (it's the entry point)

---

## Dependency Graph

```
main.py (entry point)
  │
  ├─ llm_clients.py ──> protocols.py (LLMClient)
  │
  ├─ context.py (standalone)
  │
  ├─ tool_registry.py ──> protocols.py (Tool)
  │       │
  │       └─> tools.py ──> protocols.py (Tool)
  │
  ├─ agent.py
  │     ├─> protocols.py (LLMClient)
  │     ├─> tool_registry.py
  │     ├─> context.py
  │     └─> tool_executor.py ──> tool_registry.py
  │
  └─ runner.py ──> agent.py
```

## Adding New Components

### To add a new tool:
1. Create class in [tools.py](tools.py)
2. Register in [main.py](main.py)
3. Done! No other files change.

### To add a new LLM provider:
1. Create class in [llm_clients.py](llm_clients.py)
2. Use in [main.py](main.py)
3. Done! No other files change.

### To add a new storage backend for context:
1. Create new class similar to [context.py](context.py)
2. Use in [main.py](main.py) instead of `ConversationContext`
3. Done! No other files change.

## Why This Structure?

### Testability
Each file can be tested independently:
```python
# Test tools without LLM
from tools import PingTool
tool = PingTool()
result = tool.execute("google.com")

# Test agent with mock LLM
from agent import Agent
mock_llm = MockLLMClient()
agent = Agent(mock_llm, registry, context)
```

### Maintainability
- Bug in ping? Look in [tools.py](tools.py)
- Bug in OpenAI integration? Look in [llm_clients.py](llm_clients.py)
- Bug in conversation memory? Look in [context.py](context.py)

### Extensibility
Add features without touching existing code:
- New tool? Add to [tools.py](tools.py)
- New LLM? Add to [llm_clients.py](llm_clients.py)
- New UI? Replace [runner.py](runner.py)

### Understandability
Each file is < 100 lines and does ONE thing well.

## Philosophy

This structure proves that:
1. **Agents are simple** - Core loop is ~30 lines
2. **SOLID principles work** - Easy to extend and maintain
3. **You don't need frameworks** - Standard Python is enough
4. **Separation of concerns matters** - Each file has a clear purpose

Build your own light saber. Give it 19 spinning blades if you like. 🚀
