"""
Conversation context management.

SRP (Single Responsibility Principle):
- This class has ONE job: manage conversation history
- It's just a wrapper around a list of messages that creates the "conversation illusion"
"""


class ConversationContext:
    """
    SRP: Manages conversation history

    The "context window" is just a list of messages.
    The LLM is stateless - we create the illusion of memory
    by replaying the full history with each call.
    """

    def __init__(self):
        self._messages: list[dict] = []

    def add_user_message(self, content: str) -> None:
        """Add a user message"""
        self._messages.append({"role": "user", "content": content})

    def add_assistant_message(self, message_dict: dict) -> None:
        """Add an assistant message"""
        self._messages.append(message_dict)

    def add_tool_result(self, tool_call_id: str, name: str, content: str) -> None:
        """Add a tool execution result"""
        self._messages.append({
            "tool_call_id": tool_call_id,
            "role": "tool",
            "name": name,
            "content": content,
        })

    def get_messages(self) -> list[dict]:
        """Get all messages"""
        return self._messages
