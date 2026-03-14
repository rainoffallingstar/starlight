//! Retrieval module for RAG

use crate::rag::embedding::EmbeddingService;
use crate::rag::vector_store::VectorStore;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// RAG retrieval configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalConfig {
    /// Maximum number of chunks to retrieve
    pub max_chunks: usize,
    /// Minimum similarity threshold
    pub min_similarity: f32,
    /// Maximum context length in characters
    pub max_context_length: usize,
    /// Whether to include document titles in context
    pub include_titles: bool,
    /// Whether to show chunk scores in context
    pub show_scores: bool,
}

impl Default for RetrievalConfig {
    fn default() -> Self {
        Self {
            max_chunks: 5,
            min_similarity: 0.3,
            max_context_length: 4000,
            include_titles: true,
            show_scores: false,
        }
    }
}

/// RAG retrieval service
pub struct RetrievalService {
    /// Embedding service
    embedding_service: EmbeddingService,
    /// Vector store
    vector_store: VectorStore,
    /// Retrieval configuration
    config: RetrievalConfig,
}

/// Retrieval result with context
#[derive(Debug, Clone)]
pub struct RetrievalResult {
    /// Retrieved chunks
    pub chunks: Vec<RetrievedChunk>,
    /// Formatted context string
    pub context: String,
    /// Total number of documents searched
    pub documents_searched: usize,
}

/// A retrieved text chunk
#[derive(Debug, Clone)]
pub struct RetrievedChunk {
    /// The chunk text
    pub text: String,
    /// Document title
    pub document_title: String,
    /// Document ID
    pub document_id: String,
    /// Chunk index
    pub chunk_index: usize,
    /// Similarity score
    pub score: f32,
}

impl RetrievalService {
    /// Create a new retrieval service
    pub fn new(
        embedding_service: EmbeddingService,
        vector_store: VectorStore,
        config: RetrievalConfig,
    ) -> Self {
        Self {
            embedding_service,
            vector_store,
            config,
        }
    }

    /// Retrieve relevant context for a query
    pub async fn retrieve(&mut self, query: &str) -> Result<RetrievalResult> {
        // Generate query embedding
        let query_embedding = self
            .embedding_service
            .embed_text_wrapper(query)
            .await
            .context("Failed to generate query embedding")?;

        // Search vector store
        let search_results = self.vector_store.search_with_threshold(
            &query_embedding,
            self.config.max_chunks,
            self.config.min_similarity,
        )?;

        // Convert to retrieved chunks
        let mut retrieved_chunks = Vec::new();
        for result in search_results {
            let document_title = self
                .vector_store
                .get_document(&result.embedding.document_id)
                .map(|doc| doc.title.clone())
                .unwrap_or_else(|| "Unknown Document".to_string());

            retrieved_chunks.push(RetrievedChunk {
                text: result.embedding.text.clone(),
                document_title,
                document_id: result.embedding.document_id.clone(),
                chunk_index: result.embedding.chunk_index,
                score: result.score,
            });
        }

        // Format context
        let context = self.format_context(&retrieved_chunks)?;

        // Get document count
        let documents_searched = self.vector_store.list_documents().len();

        Ok(RetrievalResult {
            chunks: retrieved_chunks,
            context,
            documents_searched,
        })
    }

    /// Retrieve without generating new embedding (uses provided)
    pub async fn retrieve_with_embedding(
        &mut self,
        query_embedding: &[f32],
    ) -> Result<RetrievalResult> {
        // Search vector store
        let search_results = self.vector_store.search_with_threshold(
            query_embedding,
            self.config.max_chunks,
            self.config.min_similarity,
        )?;

        // Convert to retrieved chunks
        let mut retrieved_chunks = Vec::new();
        for result in search_results {
            let document_title = self
                .vector_store
                .get_document(&result.embedding.document_id)
                .map(|doc| doc.title.clone())
                .unwrap_or_else(|| "Unknown Document".to_string());

            retrieved_chunks.push(RetrievedChunk {
                text: result.embedding.text.clone(),
                document_title,
                document_id: result.embedding.document_id.clone(),
                chunk_index: result.embedding.chunk_index,
                score: result.score,
            });
        }

        // Format context
        let context = self.format_context(&retrieved_chunks)?;

        // Get document count
        let documents_searched = self.vector_store.list_documents().len();

        Ok(RetrievalResult {
            chunks: retrieved_chunks,
            context,
            documents_searched,
        })
    }

    /// Format retrieved chunks into context string
    fn format_context(&self, chunks: &[RetrievedChunk]) -> Result<String> {
        if chunks.is_empty() {
            return Ok("No relevant information found in the documents.".to_string());
        }

        let mut context = String::new();

        // Add header
        context.push_str("Based on the following information:\n\n");

        // Add chunks
        for (i, chunk) in chunks.iter().enumerate() {
            if self.config.include_titles {
                context.push_str(&format!("From \"{}\":\n", chunk.document_title));
            }

            if self.config.show_scores {
                context.push_str(&format!("[Relevance: {:.2}%]\n", chunk.score * 100.0));
            }

            context.push_str(&chunk.text);

            // Add separator between chunks
            if i < chunks.len() - 1 {
                context.push_str("\n\n---\n\n");
            }
        }

        // Check context length and truncate if necessary
        if context.len() > self.config.max_context_length {
            // Truncate at sentence boundary if possible
            let truncated = self.truncate_at_boundary(&context, self.config.max_context_length);
            context = truncated;
        }

        Ok(context)
    }

    /// Truncate text at a natural boundary
    fn truncate_at_boundary(&self, text: &str, max_len: usize) -> String {
        if text.len() <= max_len {
            return text.to_string();
        }

        let trunc_text = &text[..max_len];

        // Try to find sentence end
        if let Some(pos) = trunc_text.rfind(". ") {
            if pos > max_len / 2 {
                // Don't truncate too much
                return trunc_text[..pos + 1].to_string();
            }
        }

        // Try to find paragraph end
        if let Some(pos) = trunc_text.rfind("\n\n") {
            if pos > max_len / 2 {
                return trunc_text[..pos].to_string();
            }
        }

        // Fallback to exact truncation with ellipsis
        format!("{}...", trunc_text)
    }

    /// Get vector store statistics
    pub fn get_stats(&self) -> crate::rag::vector_store::VectorStoreStats {
        self.vector_store.stats()
    }

    /// Update configuration
    pub fn update_config(&mut self, config: RetrievalConfig) {
        self.config = config;
    }
}

/// Create a system prompt with RAG context
pub fn create_rag_system_prompt(context: &str) -> String {
    format!(
        "You are a helpful assistant. Please answer the user's question based on the provided context. \
        If the context doesn't contain enough information to answer the question, say so politely.\n\n\
        Context:\n{}\n\n\
        Instructions:\n\
        - Use the provided context to answer questions\n\
        - If context is insufficient, acknowledge this\n\
        - Provide accurate, helpful responses\n\
        - Cite sources when appropriate",
        context
    )
}

/// Check if a query needs RAG (i.e., is asking about specific information)
pub fn needs_rag(query: &str) -> bool {
    let query_lower = query.to_lowercase();

    // Questions asking for specific information
    let rag_indicators = vec![
        "what is",
        "explain",
        "describe",
        "how to",
        "tell me about",
        "define",
        "who is",
        "when did",
        "where is",
        "why does",
        "find information",
        "look up",
        "research",
        "according to",
        "based on",
        "mentioned in",
    ];

    for indicator in rag_indicators {
        if query_lower.contains(indicator) {
            return true;
        }
    }

    // Common small-talk that shouldn't trigger RAG by itself.
    let small_talk = [
        "hello",
        "hi",
        "hey",
        "thanks",
        "thank you",
        "how are you",
        "how's it going",
    ];
    if small_talk.iter().any(|phrase| query_lower.contains(phrase)) {
        return false;
    }

    // Questions with question marks often seek information
    if query.contains('?') && query.len() > 10 {
        return true;
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rag::vector_store::VectorStore;

    #[test]
    fn test_needs_rag() {
        assert!(needs_rag("What is machine learning?"));
        assert!(needs_rag("Explain quantum physics"));
        assert!(needs_rag("Tell me about the history of Rome"));
        assert!(!needs_rag("Hello!"));
        assert!(!needs_rag("How are you?"));
        assert!(!needs_rag("Thanks"));
    }

    #[test]
    fn test_format_context() {
        let config = RetrievalConfig::default();
        let service = RetrievalService {
            embedding_service: EmbeddingService::mock(),
            vector_store: VectorStore::new(),
            config,
        };

        let chunks = vec![
            RetrievedChunk {
                text: "This is the first chunk about machine learning.".to_string(),
                document_title: "ML Guide".to_string(),
                document_id: "doc1".to_string(),
                chunk_index: 0,
                score: 0.95,
            },
            RetrievedChunk {
                text: "This is the second chunk about deep learning.".to_string(),
                document_title: "DL Guide".to_string(),
                document_id: "doc2".to_string(),
                chunk_index: 1,
                score: 0.87,
            },
        ];

        let context = service.format_context(&chunks).unwrap();
        assert!(context.contains("Based on the following information"));
        assert!(context.contains("ML Guide"));
        assert!(context.contains("DL Guide"));
        assert!(context.contains("---"));
    }

    #[test]
    fn test_create_rag_system_prompt() {
        let context = "Machine learning is a subset of AI.";
        let prompt = create_rag_system_prompt(context);
        assert!(prompt.contains("Machine learning"));
        assert!(prompt.contains("helpful assistant"));
    }
}
