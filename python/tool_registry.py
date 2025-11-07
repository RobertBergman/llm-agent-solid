"""
Tool registry for managing available tools.

SRP (Single Responsibility Principle):
- This class has ONE job: manage tool registration and lookup
"""

from protocols import Tool


class ToolRegistry:
    """SRP: Manages tool registration and lookup"""

    def __init__(self):
        self._tools: dict[str, Tool] = {}

    def register(self, tool: Tool) -> None:
        """Register a tool"""
        self._tools[tool.name] = tool

    def get(self, name: str) -> Tool | None:
        """Get a tool by name"""
        return self._tools.get(name)

    def get_openai_tools(self) -> list[dict]:
        """Convert tools to OpenAI format"""
        return [
            {
                "type": "function",
                "function": {
                    "name": tool.name,
                    "description": tool.description,
                    "parameters": tool.parameters,
                },
            }
            for tool in self._tools.values()
        ]
