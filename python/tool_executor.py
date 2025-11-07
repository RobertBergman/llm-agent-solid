"""
Tool execution logic.

SRP (Single Responsibility Principle):
- This class has ONE job: execute tool calls from the LLM

OCP (Open/Closed Principle):
- Can add new tools without modifying this class
- Just register them in the ToolRegistry
"""

import json
from tool_registry import ToolRegistry


class ToolExecutor:
    """OCP: Can add new tools without modifying this class"""

    def __init__(self, registry: ToolRegistry):
        self._registry = registry

    def execute(self, tool_call) -> dict:
        """Execute a tool call"""
        function_name = tool_call.function.name
        function_args = json.loads(tool_call.function.arguments)

        print(f"Tool call: {function_name} {function_args}")

        tool = self._registry.get(function_name)
        if tool is None:
            result = f"Unknown function: {function_name}"
        else:
            result = tool.execute(**function_args)

        return {
            "tool_call_id": tool_call.id,
            "role": "tool",
            "name": function_name,
            "content": result,
        }
