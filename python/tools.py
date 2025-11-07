"""
Tool implementations.

SRP (Single Responsibility Principle):
- Each tool class has one job and one reason to change
- PingTool only handles ping functionality

OCP (Open/Closed Principle):
- Easy to add new tools by creating new classes
- No need to modify existing tool code
"""

import subprocess


class PingTool:
    """SRP: Handles ONLY ping functionality"""

    @property
    def name(self) -> str:
        return "ping"

    @property
    def description(self) -> str:
        return "Ping a host on the internet to check connectivity"

    @property
    def parameters(self) -> dict:
        return {
            "type": "object",
            "properties": {
                "host": {
                    "type": "string",
                    "description": "Hostname or IP address to ping",
                },
            },
            "required": ["host"],
        }

    def execute(self, host: str) -> str:
        """Execute ping command"""
        try:
            cmd = ["ping", "-n", "5", host] if subprocess.sys.platform == "win32" else ["ping", "-c", "5", host]
            result = subprocess.run(
                cmd,
                text=True,
                stderr=subprocess.STDOUT,
                stdout=subprocess.PIPE,
                timeout=10
            )
            return result.stdout
        except Exception as e:
            return f"error: {e}"
