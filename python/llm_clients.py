"""
LLM client implementations.

SRP (Single Responsibility Principle):
- Each client class handles ONLY one LLM provider
- OpenAIClient handles OpenAI API calls
- OpenRouterClient handles OpenRouter API calls

DIP (Dependency Inversion Principle):
- All clients implement the LLMClient protocol
- High-level code depends on the protocol, not concrete implementations
- Easy to swap providers without changing other code
"""

import os
from openai import OpenAI


class OpenAIClient:
    """SRP: Handles ONLY OpenAI API calls"""

    def __init__(self, model: str = "gpt-4o-mini", api_key: str | None = None):
        self._client = OpenAI(api_key=api_key)
        self._model = model

    def complete(self, messages: list[dict], tools: list[dict]):
        """Call the OpenAI API"""
        return self._client.chat.completions.create(
            model=self._model,
            messages=messages,
            tools=tools,
        )


class OpenRouterClient:
    """SRP: Handles ONLY OpenRouter API calls"""

    def __init__(
        self,
        model: str = "minimax/minimax-m2:free",
        api_key: str | None = None,
        site_url: str | None = None,
        site_name: str | None = None,
    ):
        self._client = OpenAI(
            base_url="https://openrouter.ai/api/v1",
            api_key=api_key or os.environ.get("OPENROUTER_API_KEY"),
        )
        self._model = model
        self._site_url = site_url
        self._site_name = site_name

    def complete(self, messages: list[dict], tools: list[dict]):
        """Call the OpenRouter API"""
        extra_headers = {}
        if self._site_url:
            extra_headers["HTTP-Referer"] = self._site_url
        if self._site_name:
            extra_headers["X-Title"] = self._site_name

        return self._client.chat.completions.create(
            model=self._model,
            messages=messages,
            tools=tools,
            extra_headers=extra_headers if extra_headers else None,
            extra_body={},
        )
