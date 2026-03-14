//! AI image generation

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Image generation request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationRequest {
    /// Prompt for image generation
    pub prompt: String,
    /// Negative prompt (what to avoid)
    pub negative_prompt: Option<String>,
    /// Image width
    pub width: u32,
    /// Image height
    pub height: u32,
    /// Number of images to generate
    pub count: u32,
    /// Seed for reproducibility
    pub seed: Option<u32>,
    /// Style preset
    pub style: Option<String>,
    /// Additional parameters
    pub params: HashMap<String, serde_json::Value>,
}

impl GenerationRequest {
    /// Create a new generation request
    pub fn new(prompt: String) -> Self {
        Self {
            prompt,
            negative_prompt: None,
            width: 1024,
            height: 1024,
            count: 1,
            seed: None,
            style: None,
            params: HashMap::new(),
        }
    }

    /// Set dimensions
    pub fn with_dimensions(mut self, width: u32, height: u32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    /// Set negative prompt
    pub fn with_negative_prompt(mut self, negative_prompt: String) -> Self {
        self.negative_prompt = Some(negative_prompt);
        self
    }

    /// Set count
    pub fn with_count(mut self, count: u32) -> Self {
        self.count = count.min(4); // Most APIs limit to 4 images
        self
    }

    /// Set seed
    pub fn with_seed(mut self, seed: u32) -> Self {
        self.seed = Some(seed);
        self
    }

    /// Set style
    pub fn with_style(mut self, style: String) -> Self {
        self.style = Some(style);
        self
    }

    /// Add custom parameter
    pub fn with_param(mut self, key: String, value: serde_json::Value) -> Self {
        self.params.insert(key, value);
        self
    }
}

/// Image generation status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GenerationStatus {
    /// Task submitted
    Submitted { task_id: String },
    /// Task is processing
    Processing { task_id: String, progress: f32 },
    /// Task completed
    Completed { task_id: String },
    /// Task failed
    Failed { task_id: String, error: String },
}

/// Generated image
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedImage {
    /// Image URL
    pub url: String,
    /// Base64 data (if available)
    pub data_url: Option<String>,
    /// Image dimensions
    pub dimensions: (u32, u32),
    /// Generation metadata
    pub metadata: GenerationMetadata,
}

/// Generation metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationMetadata {
    /// Task ID
    pub task_id: String,
    /// Prompt used
    pub prompt: String,
    /// Generation time
    pub generated_at: DateTime<Utc>,
    /// Model used
    pub model: String,
    /// Seed used
    pub seed: Option<u32>,
    /// Parameters used
    pub params: HashMap<String, serde_json::Value>,
}

/// Image generation service
pub struct ImageGenerator {
    /// API endpoint
    pub endpoint: String,
    /// API key
    api_key: String,
    /// Model name
    model: String,
    /// HTTP client
    client: reqwest::Client,
}

impl ImageGenerator {
    /// Create a new image generator
    pub fn new(endpoint: String, api_key: String, model: String) -> Self {
        Self {
            endpoint,
            api_key,
            model,
            client: reqwest::Client::new(),
        }
    }

    /// Create a new image generator from configuration
    pub fn from_config(config: &crate::config::ImageGenConfig) -> Self {
        // Use endpoint builder to get the correct images endpoint
        let endpoint_builder = crate::api_endpoints::EndpointBuilder::new(config.base_url.clone());
        let images_url = endpoint_builder.images();

        Self::new(images_url, config.api_key.clone(), config.model.clone())
    }

    /// Create a mock image generator
    pub fn mock() -> Self {
        Self {
            endpoint: "mock://image-generation".to_string(),
            api_key: "mock-key".to_string(),
            model: "mock-image-model".to_string(),
            client: reqwest::Client::new(),
        }
    }

    /// Generate image (synchronous)
    pub async fn generate(&self, request: GenerationRequest) -> Result<Vec<GeneratedImage>> {
        if self.is_mock() {
            return self.mock_generate(request).await;
        }

        // Build request body
        let mut body = serde_json::json!({
            "model": self.model,
            "prompt": request.prompt,
            "n": request.count,
            "size": format!("{}x{}", request.width, request.height),
        });

        if let Some(negative) = &request.negative_prompt {
            body["negative_prompt"] = serde_json::Value::String(negative.clone());
        }

        if let Some(seed) = request.seed {
            body["seed"] = serde_json::Value::Number(serde_json::Number::from(seed));
        }

        if let Some(style) = &request.style {
            body["style"] = serde_json::Value::String(style.clone());
        }

        // Add custom parameters
        for (key, value) in &request.params {
            body[key] = value.clone();
        }

        // Send request
        let response = self
            .client
            .post(&self.endpoint)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .context("Failed to send image generation request")?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!(
                "Image generation API error: {}",
                error_text
            ));
        }

        // Parse response
        let result: serde_json::Value = response.json().await?;
        self.parse_generation_response(result, &request)
    }

    /// Generate image with async task (polling)
    pub async fn generate_async(&self, request: GenerationRequest) -> Result<GenerationStatus> {
        if self.is_mock() {
            return self.mock_generate_async(request).await;
        }

        // In a real implementation, this would submit an async task
        // and return a task ID for polling
        // For now, we'll simulate this

        let task_id = format!("task_{}", chrono::Utc::now().timestamp());

        // Submit task
        let mut body = serde_json::json!({
            "model": self.model,
            "prompt": request.prompt,
            "async": true,
            "size": format!("{}x{}", request.width, request.height),
        });

        // Add other parameters
        if let Some(negative) = &request.negative_prompt {
            body["negative_prompt"] = serde_json::Value::String(negative.clone());
        }

        let response = self
            .client
            .post(format!("{}/async", self.endpoint))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .context("Failed to submit async image generation task")?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!(
                "Async task submission error: {}",
                error_text
            ));
        }

        Ok(GenerationStatus::Submitted { task_id })
    }

    /// Check async task status
    pub async fn check_status(&self, task_id: &str) -> Result<GenerationStatus> {
        if self.is_mock() {
            return self.mock_check_status(task_id).await;
        }

        let response = self
            .client
            .get(format!("{}/status/{}", self.endpoint, task_id))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .send()
            .await
            .context("Failed to check generation status")?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!("Failed to get task status"));
        }

        let result: serde_json::Value = response.json().await?;

        match result["status"].as_str() {
            Some("processing") => {
                let progress = result["progress"].as_f64().unwrap_or(0.0) as f32;
                Ok(GenerationStatus::Processing {
                    task_id: task_id.to_string(),
                    progress,
                })
            }
            Some("completed") => Ok(GenerationStatus::Completed {
                task_id: task_id.to_string(),
            }),
            Some("failed") => {
                let error = result["error"]
                    .as_str()
                    .unwrap_or("Unknown error")
                    .to_string();
                Ok(GenerationStatus::Failed {
                    task_id: task_id.to_string(),
                    error,
                })
            }
            _ => Ok(GenerationStatus::Submitted {
                task_id: task_id.to_string(),
            }),
        }
    }

    /// Retrieve generated images for completed task
    pub async fn retrieve_results(&self, task_id: &str) -> Result<Vec<GeneratedImage>> {
        if self.is_mock() {
            return self.mock_retrieve_results(task_id).await;
        }

        let response = self
            .client
            .get(format!("{}/results/{}", self.endpoint, task_id))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .send()
            .await
            .context("Failed to retrieve generation results")?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!("Failed to retrieve results"));
        }

        let result: serde_json::Value = response.json().await?;

        // Parse images from response
        let mut images = Vec::new();
        if let Some(images_array) = result["images"].as_array() {
            for img in images_array {
                if let Some(url) = img["url"].as_str() {
                    images.push(GeneratedImage {
                        url: url.to_string(),
                        data_url: img["data_url"].as_str().map(|s| s.to_string()),
                        dimensions: (
                            img["width"].as_u64().unwrap_or(1024) as u32,
                            img["height"].as_u64().unwrap_or(1024) as u32,
                        ),
                        metadata: GenerationMetadata {
                            task_id: task_id.to_string(),
                            prompt: result["prompt"].as_str().unwrap_or("").to_string(),
                            generated_at: chrono::Utc::now(),
                            model: self.model.clone(),
                            seed: result["seed"].as_u64().map(|s| s as u32),
                            params: HashMap::new(),
                        },
                    });
                }
            }
        }

        Ok(images)
    }

    /// Check if this is a mock generator
    pub fn is_mock(&self) -> bool {
        self.endpoint.contains("mock://") || self.api_key == "mock-key"
    }

    // Mock implementations
    async fn mock_generate(&self, request: GenerationRequest) -> Result<Vec<GeneratedImage>> {
        // Simulate generation delay
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        let mut images = Vec::new();
        for i in 0..request.count {
            let task_id = format!("mock_task_{}", i);
            let url = format!("https://example.com/generated_{}.png", i);

            images.push(GeneratedImage {
                url,
                data_url: Some("data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==".to_string()), // 1x1 pixel
                dimensions: (request.width, request.height),
                metadata: GenerationMetadata {
                    task_id,
                    prompt: request.prompt.clone(),
                    generated_at: chrono::Utc::now(),
                    model: self.model.clone(),
                    seed: Some(12345_u32 + i),
                    params: request.params.clone(),
                },
            });
        }

        Ok(images)
    }

    async fn mock_generate_async(&self, _request: GenerationRequest) -> Result<GenerationStatus> {
        let task_id = format!("mock_task_{}", chrono::Utc::now().timestamp());
        Ok(GenerationStatus::Submitted { task_id })
    }

    async fn mock_check_status(&self, task_id: &str) -> Result<GenerationStatus> {
        // Simulate progress
        let timestamp = chrono::Utc::now().timestamp();
        let task_timestamp = task_id
            .split('_')
            .next_back()
            .unwrap_or("0")
            .parse::<i64>()
            .unwrap_or(0);

        let elapsed = timestamp - task_timestamp;

        if elapsed < 2 {
            Ok(GenerationStatus::Processing {
                task_id: task_id.to_string(),
                progress: (elapsed as f32 / 2.0) * 100.0,
            })
        } else {
            Ok(GenerationStatus::Completed {
                task_id: task_id.to_string(),
            })
        }
    }

    async fn mock_retrieve_results(&self, _task_id: &str) -> Result<Vec<GeneratedImage>> {
        self.mock_generate(GenerationRequest::new("mock prompt".to_string()))
            .await
    }

    /// Parse generation response from API
    fn parse_generation_response(
        &self,
        result: serde_json::Value,
        request: &GenerationRequest,
    ) -> Result<Vec<GeneratedImage>> {
        let mut images = Vec::new();

        // Parse OpenAI DALL-E style response
        if let Some(data_array) = result["data"].as_array() {
            for item in data_array {
                if let Some(url) = item["url"].as_str() {
                    images.push(GeneratedImage {
                        url: url.to_string(),
                        data_url: item["b64_json"].as_str().map(|s| s.to_string()),
                        dimensions: (request.width, request.height),
                        metadata: GenerationMetadata {
                            task_id: format!("sync_{}", chrono::Utc::now().timestamp()),
                            prompt: request.prompt.clone(),
                            generated_at: chrono::Utc::now(),
                            model: self.model.clone(),
                            seed: request.seed,
                            params: request.params.clone(),
                        },
                    });
                }
            }
        }

        Ok(images)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generation_request_builder() {
        let request = GenerationRequest::new("A beautiful landscape".to_string())
            .with_dimensions(512, 512)
            .with_negative_prompt("blurry".to_string())
            .with_count(2)
            .with_seed(42);

        assert_eq!(request.prompt, "A beautiful landscape");
        assert_eq!(request.width, 512);
        assert_eq!(request.height, 512);
        assert_eq!(request.negative_prompt, Some("blurry".to_string()));
        assert_eq!(request.count, 2);
        assert_eq!(request.seed, Some(42));
    }

    #[tokio::test]
    async fn test_mock_generator() {
        let generator = ImageGenerator::mock();
        let request = GenerationRequest::new("Test image".to_string());

        let images = generator.generate(request).await.unwrap();
        assert_eq!(images.len(), 1);
        assert!(!images[0].url.is_empty());
    }
}
