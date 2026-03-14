//! OpenAI API client

use crate::api_endpoints::EndpointBuilder;
use crate::config::{ChatMessage, ChatRequest, ModelInfo, ProviderConfig, ProviderOverride};
use crate::error::{Result, StarlightError};
use crate::retry::{retry_with_config, slow_retry, RetryConfig};
use futures::Stream;
use serde_json::json;
use std::pin::Pin;

/// Response containing both content and thinking
#[derive(Debug, Clone)]
pub struct ChatResponse {
    pub content: String,
    pub thinking: Option<String>,
}

/// OpenAI API client
pub struct OpenAIClient {
    api_key: String,
    base_url: String,
    endpoint_builder: EndpointBuilder,
    client: reqwest::Client,
    retry_config: RetryConfig,
}

/// Streaming chunk from OpenAI
#[derive(Debug)]
pub struct StreamChunk {
    pub content: String,
    pub thinking: Option<String>,
    pub finished: bool,
}

impl OpenAIClient {
    /// Create a new OpenAI client with default timeout
    pub fn new(api_key: String, base_url: String) -> Result<Self> {
        Self::new_with_timeout(api_key, base_url, 120) // Default 120 seconds
    }

    /// Create a new OpenAI client with custom timeout
    pub fn new_with_timeout(api_key: String, base_url: String, timeout_secs: u64) -> Result<Self> {
        Self::new_with_timeout_and_retry(api_key, base_url, timeout_secs, slow_retry())
    }

    /// Create a new OpenAI client with custom timeout and retry config
    pub fn new_with_timeout_and_retry(
        api_key: String,
        base_url: String,
        timeout_secs: u64,
        retry_config: RetryConfig,
    ) -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(timeout_secs))
            .build()
            .map_err(|e| {
                StarlightError::InternalError(format!("Failed to create HTTP client: {}", e))
            })?;

        let endpoint_builder = EndpointBuilder::new(base_url.clone());

        Ok(Self {
            api_key,
            base_url,
            endpoint_builder,
            client,
            retry_config,
        })
    }

    /// Send a streaming chat completion request
    pub async fn chat_completion_stream(
        &self,
        request: ChatRequest,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<StreamChunk>> + Send>>> {
        let mut body = json!({
            "model": request.model,
            "messages": request.messages,
            "stream": true,
        });

        if let Some(temp) = request.temperature {
            body["temperature"] = json!(temp);
        }
        if let Some(max_tokens) = request.max_tokens {
            body["max_tokens"] = json!(max_tokens);
        }

        let response = self
            .client
            .post(self.endpoint_builder.chat_completions())
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(StarlightError::RequestError)?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(StarlightError::InvalidResponse(format!(
                "OpenAI API error: {}",
                error_text
            )));
        }

        // Use a simpler approach for streaming
        let chunks = parse_sse_stream(response).await?;
        Ok(Box::pin(futures::stream::iter(chunks)))
    }

    /// Send a regular (non-streaming) chat completion request with retry
    pub async fn chat_completion(&self, request: ChatRequest) -> Result<ChatResponse> {
        retry_with_config(&self.retry_config, || async {
            let mut body = json!({
                "model": request.model,
                "messages": request.messages,
            });

            if let Some(temp) = request.temperature {
                body["temperature"] = json!(temp);
            }
            if let Some(max_tokens) = request.max_tokens {
                body["max_tokens"] = json!(max_tokens);
            }

            let response = self
                .client
                .post(self.endpoint_builder.chat_completions())
                .header("Authorization", format!("Bearer {}", self.api_key))
                .header("Content-Type", "application/json")
                .json(&body)
                .send()
                .await
                .map_err(|e| StarlightError::ApiError(e.to_string()))?;

            if !response.status().is_success() {
                let status = response.status();
                let error_text = response.text().await.unwrap_or_default();
                let error_msg = format!("OpenAI API error: {}", error_text);

                // Provide more specific error types based on status code
                return match status.as_u16() {
                    401 => Err(StarlightError::AuthenticationFailed(error_msg)),
                    404 => Err(StarlightError::InvalidModel(error_msg)),
                    429 => Err(StarlightError::RateLimitExceeded(error_msg)),
                    500..=599 => Err(StarlightError::ServerError(error_msg)),
                    _ => Err(StarlightError::InvalidResponse(error_msg)),
                };
            }

            let result: serde_json::Value = response
                .json()
                .await
                .map_err(|e| StarlightError::ApiError(e.to_string()))?;

            let message = &result["choices"][0]["message"];
            let content = message["content"].as_str().ok_or_else(|| {
                StarlightError::InvalidResponse("No content in response".to_string())
            })?;

            // Try to extract thinking content from reasoning_content field
            let thinking = message["reasoning_content"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());

            Ok(ChatResponse {
                content: content.to_string(),
                thinking,
            })
        })
        .await
    }

    /// Simple chat with one message (non-streaming)
    pub async fn chat(&self, model: &str, message: &str) -> Result<ChatResponse> {
        let request = ChatRequest {
            model: model.to_string(),
            messages: vec![
                ChatMessage::system("You are a helpful assistant."),
                ChatMessage::user(message),
            ],
            temperature: Some(0.7),
            max_tokens: Some(1000),
            stream: false,
        };

        self.chat_completion(request).await
    }

    /// Simple chat with streaming
    pub async fn chat_stream(
        &self,
        model: &str,
        message: &str,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<StreamChunk>> + Send>>> {
        let request = ChatRequest {
            model: model.to_string(),
            messages: vec![
                ChatMessage::system("You are a helpful assistant."),
                ChatMessage::user(message),
            ],
            temperature: Some(0.7),
            max_tokens: Some(1000),
            stream: true,
        };

        self.chat_completion_stream(request).await
    }

    /// Chat with full conversation context (non-streaming)
    pub async fn chat_with_context(
        &self,
        model: &str,
        messages: &[ChatMessage],
    ) -> Result<ChatResponse> {
        let request = ChatRequest {
            model: model.to_string(),
            messages: messages.to_vec(),
            temperature: Some(0.7),
            max_tokens: Some(1000),
            stream: false,
        };

        self.chat_completion(request).await
    }

    /// Chat with full conversation context (streaming)
    pub async fn chat_stream_with_context(
        &self,
        model: &str,
        messages: &[ChatMessage],
    ) -> Result<Pin<Box<dyn Stream<Item = Result<StreamChunk>> + Send>>> {
        let request = ChatRequest {
            model: model.to_string(),
            messages: messages.to_vec(),
            temperature: Some(0.7),
            max_tokens: Some(1000),
            stream: true,
        };

        self.chat_completion_stream(request).await
    }

    /// Create a new OpenAI client from provider config
    pub fn from_config(provider_config: &ProviderConfig) -> Result<Self> {
        let timeout = provider_config.timeout.unwrap_or(120); // Default 120 seconds
        let max_retries = provider_config.max_retries.unwrap_or(3);
        let retry_backoff = provider_config.retry_backoff.unwrap_or(2);

        let retry_config = RetryConfig {
            max_attempts: max_retries,
            initial_delay: std::time::Duration::from_secs(retry_backoff),
            backoff_multiplier: 2.0,
            max_delay: std::time::Duration::from_secs(60),
            retry_on_rate_limit: true,
        };

        Self::new_with_timeout_and_retry(
            provider_config.api_key.clone(),
            provider_config.baseurl.clone(),
            timeout,
            retry_config,
        )
    }

    /// Create a new OpenAI client from provider override
    pub fn from_override(provider_override: &ProviderOverride) -> Result<Self> {
        let timeout = provider_override.timeout.unwrap_or(120); // Default 120 seconds
        let max_retries = provider_override.max_retries.unwrap_or(3);
        let retry_backoff = provider_override.retry_backoff.unwrap_or(2);

        let retry_config = RetryConfig {
            max_attempts: max_retries,
            initial_delay: std::time::Duration::from_secs(retry_backoff),
            backoff_multiplier: 2.0,
            max_delay: std::time::Duration::from_secs(60),
            retry_on_rate_limit: true,
        };

        Self::new_with_timeout_and_retry(
            provider_override.api_key.clone(),
            provider_override.baseurl.clone(),
            timeout,
            retry_config,
        )
    }

    /// List available models from the API
    pub async fn list_models(&self) -> Result<Vec<ModelInfo>> {
        let models_url = self.endpoint_builder.models();

        let response = self
            .client
            .get(models_url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .timeout(std::time::Duration::from_secs(10)) // 10 second timeout
            .send()
            .await
            .map_err(StarlightError::RequestError)?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            return Err(StarlightError::InvalidResponse(format!(
                "Failed to list models from API: {} (Status: {})",
                error_text, status
            )));
        }

        let result: serde_json::Value = response
            .json()
            .await
            .map_err(|e| StarlightError::ApiError(e.to_string()))?;

        let mut models = Vec::new();

        if let Some(data) = result["data"].as_array() {
            for model_data in data {
                if let Some(id) = model_data["id"].as_str() {
                    let mut model_info = ModelInfo::new(id.to_string());

                    // Extract additional information if available
                    if let Some(obj) = model_data.as_object() {
                        if let Some(name) = obj.get("object").and_then(|v| v.as_str()) {
                            if name != "model" {
                                model_info.name = Some(name.to_string());
                            }
                        }

                        // Try to get model capabilities from common fields
                        if let Some(owned_by) = obj.get("owned_by").and_then(|v| v.as_str()) {
                            if owned_by.contains("vision") || id.to_lowercase().contains("vision") {
                                model_info.supports_vision = Some(true);
                            }
                        }

                        // Check for long context support based on model name
                        if id.contains("32k") || id.contains("128k") || id.contains("256k") {
                            model_info.max_context =
                                Some(id.parse::<usize>().unwrap_or_else(|_| {
                                    if id.contains("32k") {
                                        32000
                                    } else if id.contains("128k") {
                                        128000
                                    } else if id.contains("256k") {
                                        256000
                                    } else {
                                        0
                                    }
                                }));
                        }

                        // Assume streaming support for most models
                        model_info.supports_streaming = Some(true);
                    }

                    models.push(model_info);
                }
            }
        }

        Ok(models)
    }

    /// Test connection to the API
    pub async fn test_connection(&self) -> Result<bool> {
        // Try to list models as a connection test
        match self.list_models().await {
            Ok(_) => Ok(true),
            Err(e) => {
                // Check if it's an authentication error
                let error_msg = e.to_string().to_lowercase();
                if error_msg.contains("unauthorized")
                    || error_msg.contains("401")
                    || error_msg.contains("invalid")
                {
                    Err(StarlightError::AuthenticationFailed(
                        "Authentication failed: Invalid API key".to_string(),
                    ))
                } else if error_msg.contains("timeout") || error_msg.contains("timed out") {
                    Err(StarlightError::Timeout(30))
                } else if error_msg.contains("not found") || error_msg.contains("404") {
                    Err(StarlightError::InvalidProvider(
                        "Endpoint not found: Invalid API URL".to_string(),
                    ))
                } else {
                    Err(e)
                }
            }
        }
    }

    /// Test connection with detailed diagnostics
    pub async fn test_connection_detailed(&self) -> Result<ConnectionTestResult> {
        let start_time = std::time::Instant::now();

        // Test the base URL connectivity first
        let test_url = self
            .base_url
            .split('/')
            .take(3)
            .collect::<Vec<_>>()
            .join("/");
        let connectivity_test = self
            .client
            .get(test_url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .timeout(std::time::Duration::from_secs(5))
            .send()
            .await;

        let connectivity_success = connectivity_test.is_ok_and(|r| r.status().is_success());

        if !connectivity_success {
            return Ok(ConnectionTestResult {
                success: false,
                response_time_ms: start_time.elapsed().as_millis() as u64,
                model_count: None,
                error_message: Some("Base URL not reachable".to_string()),
                api_version: None,
            });
        }

        // Now test models endpoint
        match self.list_models().await {
            Ok(models) => {
                let response_time = start_time.elapsed().as_millis() as u64;
                Ok(ConnectionTestResult {
                    success: true,
                    response_time_ms: response_time,
                    model_count: Some(models.len()),
                    error_message: None,
                    api_version: Some("v1".to_string()), // Most OpenAI-compatible APIs use v1
                })
            }
            Err(e) => {
                let response_time = start_time.elapsed().as_millis() as u64;
                let error_msg = e.to_string();

                // Categorize the error
                let detailed_error = if error_msg.to_lowercase().contains("unauthorized") {
                    "Invalid API key or authentication failed"
                } else if error_msg.to_lowercase().contains("timeout") {
                    "Request timed out"
                } else if error_msg.to_lowercase().contains("not found") {
                    "API endpoint not found"
                } else {
                    &error_msg
                };

                Ok(ConnectionTestResult {
                    success: false,
                    response_time_ms: response_time,
                    model_count: None,
                    error_message: Some(detailed_error.to_string()),
                    api_version: None,
                })
            }
        }
    }
}

/// Parse Server-Sent Events (SSE) stream from OpenAI API response
async fn parse_sse_stream(response: reqwest::Response) -> Result<Vec<Result<StreamChunk>>> {
    let mut chunks = Vec::new();
    let mut content = String::new();
    let mut thinking_content = String::new();

    // Read the response as bytes and handle UTF-8 properly
    let bytes = response
        .bytes()
        .await
        .map_err(StarlightError::RequestError)?;
    let text = String::from_utf8_lossy(&bytes);

    for line in text.lines() {
        if let Some(data) = line.strip_prefix("data: ") {
            // Skip "data: [DONE]" message
            if data.trim() == "[DONE]" {
                chunks.push(Ok(StreamChunk {
                    content: String::new(),
                    thinking: None,
                    finished: true,
                }));
                continue;
            }

            // Parse JSON data
            if let Ok(json_value) = serde_json::from_str::<serde_json::Value>(data) {
                if let Some(choices) = json_value["choices"].as_array() {
                    if let Some(choice) = choices.first() {
                        if let Some(delta) = choice["delta"].as_object() {
                            // Extract reasoning_content (thinking) first
                            if let Some(reasoning_delta) =
                                delta.get("reasoning_content").and_then(|v| v.as_str())
                            {
                                if !reasoning_delta.is_empty() {
                                    thinking_content.push_str(reasoning_delta);
                                    chunks.push(Ok(StreamChunk {
                                        content: String::new(),
                                        thinking: Some(reasoning_delta.to_string()),
                                        finished: false,
                                    }));
                                }
                            }

                            // Then extract content
                            if let Some(content_delta) =
                                delta.get("content").and_then(|v| v.as_str())
                            {
                                if !content_delta.is_empty() {
                                    content.push_str(content_delta);
                                    chunks.push(Ok(StreamChunk {
                                        content: content_delta.to_string(),
                                        thinking: None,
                                        finished: false,
                                    }));
                                }
                            }
                        }

                        // Check if this is the last chunk
                        if let Some(finish_reason) =
                            choice.get("finish_reason").and_then(|v| v.as_str())
                        {
                            if finish_reason == "stop" {
                                chunks.push(Ok(StreamChunk {
                                    content: String::new(),
                                    thinking: None,
                                    finished: true,
                                }));
                            }
                        }
                    }
                }
            }
        }
    }

    // If no streaming chunks were created but we have content, return it as one chunk
    if chunks.is_empty() && !content.is_empty() {
        chunks.push(Ok(StreamChunk {
            content,
            thinking: if !thinking_content.is_empty() {
                Some(thinking_content)
            } else {
                None
            },
            finished: true,
        }));
    }

    Ok(chunks)
}

/// Result of a connection test with diagnostics
#[derive(Debug, Clone)]
pub struct ConnectionTestResult {
    pub success: bool,
    pub response_time_ms: u64,
    pub model_count: Option<usize>,
    pub error_message: Option<String>,
    pub api_version: Option<String>,
}
