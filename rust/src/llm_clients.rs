/**
 * LLM client implementations.
 *
 * SRP (Single Responsibility Principle):
 * - Each client struct handles ONLY one LLM provider
 * - OpenAIClient handles OpenAI API calls
 * - OpenRouterClient handles OpenRouter API calls
 *
 * DIP (Dependency Inversion Principle):
 * - All clients implement the LLMClient trait
 * - High-level code depends on the trait, not concrete implementations
 * - Easy to swap providers without changing other code
 */

use crate::protocols::LLMClient;
use async_openai::{config::OpenAIConfig, types::{
    ChatCompletionRequestMessage, ChatCompletionTool, CreateChatCompletionRequest,
}, Client};
use async_trait::async_trait;
use serde_json::Value;

/**
 * SRP: Handles ONLY OpenAI API calls
 */
pub struct OpenAIClient {
    client: Client<OpenAIConfig>,
    model: String,
}

impl OpenAIClient {
    #[allow(dead_code)]
    pub fn new(model: impl Into<String>) -> Self {
        Self {
            client: Client::new(),
            model: model.into(),
        }
    }

    #[allow(dead_code)]
    pub fn with_api_key(model: impl Into<String>, api_key: impl Into<String>) -> Self {
        let config = OpenAIConfig::new().with_api_key(api_key);
        Self {
            client: Client::with_config(config),
            model: model.into(),
        }
    }
}

#[async_trait]
impl LLMClient for OpenAIClient {
    async fn complete(
        &self,
        messages: Vec<Value>,
        tools: Vec<Value>,
    ) -> anyhow::Result<Value> {
        let messages: Vec<ChatCompletionRequestMessage> =
            serde_json::from_value(Value::Array(messages))?;

        let tools: Vec<ChatCompletionTool> =
            serde_json::from_value(Value::Array(tools))?;

        let request = CreateChatCompletionRequest {
            model: self.model.clone(),
            messages,
            tools: Some(tools),
            ..Default::default()
        };

        let response = self.client.chat().create(request).await?;
        Ok(serde_json::to_value(response)?)
    }
}

/**
 * SRP: Handles ONLY OpenRouter API calls
 */
pub struct OpenRouterClient {
    client: Client<OpenAIConfig>,
    model: String,
}

impl OpenRouterClient {
    pub fn new(model: impl Into<String>) -> Self {
        let api_key = std::env::var("OPENROUTER_API_KEY")
            .expect("OPENROUTER_API_KEY must be set");

        let config = OpenAIConfig::new()
            .with_api_key(api_key)
            .with_api_base("https://openrouter.ai/api/v1");

        Self {
            client: Client::with_config(config),
            model: model.into(),
        }
    }

    #[allow(dead_code)]
    pub fn with_config(
        model: impl Into<String>,
        api_key: impl Into<String>,
        _site_url: Option<String>,
        _site_name: Option<String>,
    ) -> Self {
        let config = OpenAIConfig::new()
            .with_api_key(api_key)
            .with_api_base("https://openrouter.ai/api/v1");

        Self {
            client: Client::with_config(config),
            model: model.into(),
        }
    }
}

#[async_trait]
impl LLMClient for OpenRouterClient {
    async fn complete(
        &self,
        messages: Vec<Value>,
        tools: Vec<Value>,
    ) -> anyhow::Result<Value> {
        let messages: Vec<ChatCompletionRequestMessage> =
            serde_json::from_value(Value::Array(messages))?;

        let tools: Vec<ChatCompletionTool> =
            serde_json::from_value(Value::Array(tools))?;

        let request = CreateChatCompletionRequest {
            model: self.model.clone(),
            messages,
            tools: Some(tools),
            ..Default::default()
        };

        let response = self.client.chat().create(request).await?;
        Ok(serde_json::to_value(response)?)
    }
}
