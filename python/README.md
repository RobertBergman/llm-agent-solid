# Simple LLM Agent

A minimal implementation of an LLM agent demonstrating that agents are just: **LLM + Loop + Tools**

Built following SOLID principles for maintainability and extensibility.

## Project Structure

Each file has a single responsibility, making the codebase easy to understand and extend:

```
my_agent/
├── protocols.py         # Interface definitions (ISP)
├── tools.py            # Tool implementations (SRP, OCP)
├── tool_registry.py    # Tool management (SRP)
├── context.py          # Conversation history (SRP)
├── llm_clients.py      # LLM provider implementations (SRP, DIP)
├── tool_executor.py    # Tool execution logic (SRP, OCP)
├── agent.py            # Core agent loop (DIP)
├── runner.py           # User interaction (SRP)
└── main.py             # Dependency injection & composition
```

**Why this structure?**
- **Easy to find things** - Each component has its own file
- **Easy to test** - Mock any dependency by file
- **Easy to extend** - Add new tools/providers without touching core code
- **Easy to understand** - Clear separation of concerns

## Architecture

### Dependency Flow

```
main.py (composes everything)
  ├─> llm_clients.py (OpenAI or OpenRouter)
  ├─> context.py (conversation history)
  ├─> tool_registry.py (manages tools)
  │     └─> tools.py (PingTool, etc.)
  ├─> agent.py (core loop)
  │     ├─> protocols.py (LLMClient, Tool interfaces)
  │     └─> tool_executor.py (executes tools)
  └─> runner.py (user interaction)
```

**Key insight**: `Agent` only depends on **protocols**, not concrete implementations!

### SOLID Principles Applied

1. **Single Responsibility Principle (SRP)**
   - Each file/class has ONE job:
     - [protocols.py](protocols.py) - Define interfaces
     - [tools.py](tools.py) - Implement tools
     - [tool_registry.py](tool_registry.py) - Manage tool registration
     - [context.py](context.py) - Store conversation history
     - [llm_clients.py](llm_clients.py) - Call LLM APIs
     - [tool_executor.py](tool_executor.py) - Execute tool calls
     - [agent.py](agent.py) - Orchestrate the agent loop
     - [runner.py](runner.py) - Handle user interaction
     - [main.py](main.py) - Compose dependencies

2. **Open/Closed Principle (OCP)**
   - Add new tools → Create class in [tools.py](tools.py), register in [main.py](main.py)
   - Add new LLM → Create class in [llm_clients.py](llm_clients.py), use in [main.py](main.py)
   - No need to modify existing code!

3. **Liskov Substitution Principle (LSP)**
   - All tools interchangeable through `Tool` protocol
   - All LLM clients interchangeable through `LLMClient` protocol

4. **Interface Segregation Principle (ISP)**
   - Minimal protocols in [protocols.py](protocols.py)
   - Tools only implement: `name`, `description`, `parameters`, `execute`
   - LLM clients only implement: `complete`

5. **Dependency Inversion Principle (DIP)**
   - [agent.py](agent.py) depends on abstractions (protocols)
   - NOT on concrete implementations
   - Dependencies injected in [main.py](main.py)

## Setup

1. Install dependencies:
```bash
pip install -r requirements.txt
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

3. Choose your LLM provider in [main.py](main.py) (line ~49):
   ```python
   # OpenAI
   llm_client = OpenAIClient(model="gpt-4o-mini")

   # OR OpenRouter (loads OPENROUTER_API_KEY from .env automatically)
   llm_client = OpenRouterClient(model="minimax/minimax-m2:free")
   ```

4. Run the agent:
```bash
python main.py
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

## Swapping LLM Providers

**This is the power of Dependency Inversion!** The `Agent` class depends on the `LLMClient` protocol (abstraction), not on concrete implementations like `OpenAIClient` or `OpenRouterClient`.

To switch providers, just change **one line** in `main()`:

```python
# Use OpenAI
llm_client = OpenAIClient(model="gpt-4o-mini")

# Use OpenRouter (free models!)
llm_client = OpenRouterClient(model="minimax/minimax-m2:free")

# The Agent doesn't know or care which one you use!
agent = Agent(llm_client, tool_registry, context)
```

Want to add support for Anthropic, Ollama, or any other provider? Just create a new client class that implements the `LLMClient` protocol:

```python
class AnthropicClient:
    """Add Claude support without modifying any existing code"""

    def complete(self, messages: list[dict], tools: list[dict]):
        # Your Anthropic API implementation
        pass

# Now you can use it!
llm_client = AnthropicClient(model="claude-sonnet-4")
```

## Extending the System

### Adding New Tools

Thanks to the Open/Closed Principle, adding tools requires NO changes to existing code:

**Step 1**: Add tool class to [tools.py](tools.py):
```python
class WhoisTool:
    """New tool - no modification of existing code needed!"""

    @property
    def name(self) -> str:
        return "whois"

    @property
    def description(self) -> str:
        return "Look up domain registration information"

    @property
    def parameters(self) -> dict:
        return {
            "type": "object",
            "properties": {
                "domain": {
                    "type": "string",
                    "description": "Domain name to look up",
                },
            },
            "required": ["domain"],
        }

    def execute(self, domain: str) -> str:
        # Your implementation here
        import subprocess
        result = subprocess.run(["whois", domain], capture_output=True, text=True)
        return result.stdout
```

**Step 2**: Register in [main.py](main.py):
```python
from tools import PingTool, WhoisTool  # Add import

tool_registry.register(PingTool())
tool_registry.register(WhoisTool())    # Register it!
```

That's it! The LLM will automatically learn about your new tool.

### Adding New LLM Providers

**Step 1**: Add client class to [llm_clients.py](llm_clients.py):
```python
class AnthropicClient:
    """Add Claude support"""

    def __init__(self, model: str = "claude-sonnet-4"):
        from anthropic import Anthropic
        self._client = Anthropic()
        self._model = model

    def complete(self, messages: list[dict], tools: list[dict]):
        # Implement Anthropic API call
        # Convert messages/tools to Anthropic format
        # Return response in expected format
        pass
```

**Step 2**: Use in [main.py](main.py):
```python
from llm_clients import AnthropicClient  # Add import

llm_client = AnthropicClient(model="claude-sonnet-4")  # Use it!
```

Zero changes to [agent.py](agent.py), [context.py](context.py), or any other files!

## Key Concepts

### The "Context Window" is Just a List
The conversation history is stored in `ConversationContext` as a simple list of message dictionaries. Multi-turn conversations work by replaying the entire history with each LLM call.

### The LLM is Stateless
The LLM doesn't remember anything. We create the illusion of memory by sending the full conversation history each time.

### Tools are Just Functions
The LLM can't actually execute anything. When it decides a tool is needed, it returns a structured response that our Python code executes.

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
- **Extensible**: Add new tools without modifying existing code
- **Maintainable**: Clear responsibilities and dependencies
- **Flexible**: Easy to swap implementations (e.g., different LLM providers)
- **Type-safe**: Uses Python type hints throughout

## Credits

Inspired by Thomas Ptacek's blog post: ["Agents are mostly loops, context windows and tools"](https://fly.io/blog/agents-are-mostly-loops/)
