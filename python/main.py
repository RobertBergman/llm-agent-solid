"""
Simple LLM Agent with SOLID Principles

Entry point - demonstrates dependency injection and composition.

This file shows how easy it is to:
1. Choose an LLM provider (just swap one line!)
2. Register tools (just add to the list!)
3. Compose the agent (inject dependencies)
4. Run it!

The entire codebase is organized by responsibility:
- protocols.py: Interface definitions
- tools.py: Tool implementations
- tool_registry.py: Tool management
- context.py: Conversation history
- llm_clients.py: LLM provider implementations
- tool_executor.py: Tool execution logic
- agent.py: Core agent loop
- runner.py: User interaction
- main.py: Dependency injection & composition
"""

from dotenv import load_dotenv

from llm_clients import OpenAIClient, OpenRouterClient
from context import ConversationContext
from tool_registry import ToolRegistry
from tools import PingTool
from agent import Agent
from runner import AgentRunner

# Load environment variables from .env file
load_dotenv()


def main():
    """
    Compose the agent with dependency injection.

    This is where SOLID principles shine:
    - Want a different LLM? Change one line.
    - Want different tools? Add to registry.
    - Everything is modular and testable.
    """

    # ===== Choose your LLM provider =====
    # Thanks to DIP, these are completely interchangeable!

    # Option 1: OpenAI
    # llm_client = OpenAIClient(model="gpt-4o-mini")

    # Option 2: OpenRouter (free models available!)
    llm_client = OpenRouterClient(
        model="minimax/minimax-m2:free",
        site_url="https://github.com/yourusername/my_agent",  # Optional
        site_name="My Agent",  # Optional
    )

    # Option 3: Add your own!
    # Just create a class that implements the LLMClient protocol

    # ===== Set up dependencies =====
    context = ConversationContext()
    tool_registry = ToolRegistry()

    # ===== Register tools =====
    # Thanks to OCP, adding tools is trivial!
    tool_registry.register(PingTool())
    # tool_registry.register(TracerouteTool())  # Easy to extend!
    # tool_registry.register(WhoisTool())       # Just create & register!

    # ===== Compose the agent =====
    # All dependencies injected - testable and modular
    agent = Agent(llm_client, tool_registry, context)

    # ===== Run it! =====
    runner = AgentRunner(agent)
    runner.run()


if __name__ == "__main__":
    main()
