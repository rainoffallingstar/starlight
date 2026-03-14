//! Embedding service for text vectorization

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Embedding service for converting text to vectors
pub struct EmbeddingService {
    /// API endpoint
    endpoint: String,
    /// API key
    api_key: String,
    /// Model name
    model: String,
    /// HTTP client
    client: reqwest::Client,
}

/// Embedding response from API
#[derive(Debug, Deserialize)]
struct EmbeddingResponse {
    data: Vec<EmbeddingData>,
}

/// Embedding data
#[derive(Debug, Deserialize)]
struct EmbeddingData {
    embedding: Vec<f32>,
    index: usize,
}

impl EmbeddingService {
    /// Create a new embedding service
    pub fn new(endpoint: String, api_key: String, model: String) -> Self {
        Self {
            endpoint,
            api_key,
            model,
            client: reqwest::Client::new(),
        }
    }

    /// Create an embedding service from a provider config
    pub fn from_provider(provider_config: &crate::config::ProviderConfig) -> Self {
        // Use endpoint builder to get the correct embeddings endpoint
        let endpoint_builder =
            crate::api_endpoints::EndpointBuilder::new(provider_config.baseurl.clone());
        let embeddings_url = endpoint_builder.embeddings();

        Self::new(
            embeddings_url,
            provider_config.api_key.clone(),
            "text-embedding-3-small".to_string(),
        )
    }

    /// Generate embeddings for a single text
    pub async fn embed_text(&self, text: &str) -> Result<Vec<f32>> {
        let response = self.embed_batch(&[text]).await?;
        if response.is_empty() {
            return Err(anyhow::anyhow!("No embedding returned"));
        }
        Ok(response[0].clone())
    }

    /// Generate embeddings for multiple texts (batch)
    pub async fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        let body = serde_json::json!({
            "model": self.model,
            "input": texts,
        });

        // Some APIs might have different formats
        // This is a generic OpenAI-compatible format

        let api_response = self
            .client
            .post(&self.endpoint)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .context("Failed to send embedding request")?;

        let status = api_response.status();
        if !status.is_success() {
            let error_text = api_response.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!(
                "Embedding API error ({}): {}",
                status,
                error_text
            ));
        }

        let response: EmbeddingResponse = api_response
            .json()
            .await
            .context("Failed to parse embedding response")?;

        // Sort by index and extract embeddings (preserve input order).
        let mut data = response.data;
        data.sort_by_key(|d| d.index);
        Ok(data.into_iter().map(|d| d.embedding).collect())
    }

    /// Create a mock embedding service for testing
    pub fn mock() -> Self {
        Self {
            endpoint: "mock://embeddings".to_string(),
            api_key: "mock-key".to_string(),
            model: "mock-embedding-model".to_string(),
            client: reqwest::Client::new(),
        }
    }
}

/// Check if this is a mock service
impl EmbeddingService {
    pub fn is_mock(&self) -> bool {
        self.endpoint.contains("mock://") || self.api_key == "mock-key"
    }

    /// Generate mock embeddings for testing
    pub async fn mock_embed(&self, text: &str) -> Vec<f32> {
        // Generate a deterministic but pseudo-random embedding based on text
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        let hash = hasher.finish();

        // Create a 1536-dimensional vector (common for OpenAI embeddings)
        let mut embedding = Vec::with_capacity(1536);
        for i in 0..1536 {
            let value = ((hash >> (i % 64)) % 1000) as f32 / 1000.0;
            embedding.push(value * 2.0 - 1.0); // Normalize to [-1, 1]
        }

        // Normalize the vector
        let norm = (embedding.iter().map(|x| x * x).sum::<f32>()).sqrt();
        if norm > 0.0 {
            for v in embedding.iter_mut() {
                *v /= norm;
            }
        }

        embedding
    }
}

/// Override the embed_text method for mock mode
impl EmbeddingService {
    pub async fn embed_text_wrapper(&self, text: &str) -> Result<Vec<f32>> {
        if self.is_mock() {
            Ok(self.mock_embed(text).await)
        } else {
            self.embed_text(text).await
        }
    }

    pub async fn embed_batch_wrapper(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        if self.is_mock() {
            let mut embeddings = Vec::new();
            for text in texts {
                embeddings.push(self.mock_embed(text).await);
            }
            Ok(embeddings)
        } else {
            self.embed_batch(texts).await
        }
    }
}

/// Vector operations
pub struct VectorOps;

impl VectorOps {
    /// Calculate cosine similarity between two vectors
    pub fn cosine_similarity(a: &[f32], b: &[f32]) -> Result<f32> {
        if a.len() != b.len() {
            return Err(anyhow::anyhow!("Vectors must have same dimension"));
        }

        if a.is_empty() {
            return Ok(0.0);
        }

        let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

        if norm_a == 0.0 || norm_b == 0.0 {
            return Ok(0.0);
        }

        Ok(dot_product / (norm_a * norm_b))
    }

    /// Calculate Euclidean distance between two vectors
    pub fn euclidean_distance(a: &[f32], b: &[f32]) -> Result<f32> {
        if a.len() != b.len() {
            return Err(anyhow::anyhow!("Vectors must have same dimension"));
        }

        let sum_squares: f32 = a.iter().zip(b.iter()).map(|(x, y)| (x - y).powi(2)).sum();

        Ok(sum_squares.sqrt())
    }
}

/// Document embedding with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentEmbedding {
    /// The embedded text
    pub text: String,
    /// The embedding vector
    pub embedding: Vec<f32>,
    /// Source document ID
    pub document_id: String,
    /// Chunk index
    pub chunk_index: usize,
    /// Additional metadata
    pub metadata: HashMap<String, serde_json::Value>,
}

impl DocumentEmbedding {
    /// Create a new document embedding
    pub fn new(text: String, embedding: Vec<f32>, document_id: String, chunk_index: usize) -> Self {
        Self {
            text,
            embedding,
            document_id,
            chunk_index,
            metadata: HashMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![1.0, 0.0, 0.0];
        assert_eq!(VectorOps::cosine_similarity(&a, &b).unwrap(), 1.0);

        let c = vec![0.0, 1.0, 0.0];
        assert_eq!(VectorOps::cosine_similarity(&a, &c).unwrap(), 0.0);

        let d = vec![-1.0, 0.0, 0.0];
        assert_eq!(VectorOps::cosine_similarity(&a, &d).unwrap(), -1.0);
    }

    #[tokio::test]
    async fn test_mock_embedding() {
        let service = EmbeddingService::mock();
        let text1 = "Hello world";
        let text2 = "Hello world";
        let text3 = "Different text";

        let emb1 = service.embed_text_wrapper(text1).await.unwrap();
        let emb2 = service.embed_text_wrapper(text2).await.unwrap();
        let emb3 = service.embed_text_wrapper(text3).await.unwrap();

        // Same text should produce same embedding
        assert_eq!(emb1, emb2);

        // Different text should produce different embedding
        assert_ne!(emb1, emb3);

        // All embeddings should have the same dimension
        assert_eq!(emb1.len(), 1536);
        assert_eq!(emb3.len(), 1536);
    }
}
