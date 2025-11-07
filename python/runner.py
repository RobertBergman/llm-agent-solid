"""
Agent runner - handles the interactive loop.

SRP (Single Responsibility Principle):
- This class has ONE job: handle user interaction
- It doesn't know about LLMs, tools, or contexts
- It just asks for input and displays output
"""

from agent import Agent


class AgentRunner:
    """SRP: Handles ONLY the interactive loop"""

    def __init__(self, agent: Agent):
        self._agent = agent

    def run(self) -> None:
        """Main conversation loop"""
        print("Simple Agent (type 'quit' to exit)")
        print("=" * 50)

        while True:
            try:
                user_input = input("\n> ")

                if user_input.lower() in ['quit', 'exit', 'q']:
                    print("Goodbye!")
                    break

                if not user_input.strip():
                    continue

                result = self._agent.process(user_input)
                print(f"\n>>> {result}")

            except KeyboardInterrupt:
                print("\n\nGoodbye!")
                break
            except Exception as e:
                print(f"\nError: {e}")
