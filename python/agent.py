"""
Core agent implementation.

DIP (Dependency Inversion Principle):
- Agent depends on abstractions (LLMClient protocol, ToolRegistry, ConversationContext)
- NOT on concrete implementations (OpenAIClient, PingTool, etc.)
- All dependencies are injected at construction time

This is the heart of the agent - just an LLM + Loop + Tools
"""

from protocols import LLMClient
from tool_registry import ToolRegistry
from context import ConversationContext
from tool_executor import ToolExecutor


class Agent:
    """
    DIP: Depends on abstractions (ToolRegistry, LLMClient, ConversationContext)
    not concrete implementations

    The agent is deceptively simple:
    1. Send user message + context to LLM
    2. If LLM wants to use tools, execute them
    3. Loop back until LLM returns final answer
    """

    def __init__(
        self,
        llm_client: LLMClient,
        tool_registry: ToolRegistry,
        context: ConversationContext,
    ):
        self._llm = llm_client
        self._registry = tool_registry
        self._context = context
        self._executor = ToolExecutor(tool_registry)

    def process(self, user_input: str) -> str:
        """
        Process a single user input through the agent loop.
        The LLM decides when to use tools!
        """
        self._context.add_user_message(user_input)

        while True:
            response = self._llm.complete(
                self._context.get_messages(),
                self._registry.get_openai_tools()
            )

            message = response.choices[0].message
            self._context.add_assistant_message(message.model_dump(exclude_unset=True))

            if message.tool_calls:
                # Execute each tool call
                for tool_call in message.tool_calls:
                    result = self._executor.execute(tool_call)
                    self._context.add_tool_result(
                        result["tool_call_id"],
                        result["name"],
                        result["content"]
                    )
                # Loop back to get final answer
                continue
            else:
                return message.content or ""
