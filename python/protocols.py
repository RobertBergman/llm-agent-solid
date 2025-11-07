"""
Protocol definitions for the agent system.

ISP (Interface Segregation Principle):
- Minimal interfaces that define only what's necessary
- Tools and LLM clients only need to implement what they use
"""

from typing import Protocol


class Tool(Protocol):
    """Protocol for tools - defines minimal interface for all tools"""

    @property
    def name(self) -> str:
        """Tool name for registration"""
        ...

    @property
    def description(self) -> str:
        """What this tool does"""
        ...

    @property
    def parameters(self) -> dict:
        """OpenAI function parameters schema"""
        ...

    def execute(self, **kwargs) -> str:
        """Execute the tool with given arguments"""
        ...


class LLMClient(Protocol):
    """Protocol for LLM clients - enables swapping providers"""

    def complete(self, messages: list[dict], tools: list[dict]):
        """Call the LLM API"""
        ...
