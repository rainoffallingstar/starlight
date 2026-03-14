//! Vector store for RAG

use crate::rag::embedding::DocumentEmbedding;
use crate::rag::embedding::VectorOps;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// In-memory vector store with persistence
pub struct VectorStore {
    /// Stored embeddings
    embeddings: Vec<DocumentEmbedding>,
    /// Document metadata
    documents: HashMap<String, DocumentMetadata>,
    /// Store directory for persistence
    store_dir: Option<String>,
    /// Maximum number of embeddings to keep in memory
    max_embeddings: usize,
    /// Maximum memory size in bytes (approximate)
    max_memory_bytes: usize,
    /// Current memory usage estimate
    current_memory_bytes: usize,
}

impl Default for VectorStore {
    fn default() -> Self {
        Self::new()
    }
}

/// Document metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentMetadata {
    /// Document ID
    pub id: String,
    /// Document title
    pub title: String,
    /// Document source (file path, URL, etc.)
    pub source: String,
    /// Document type (pdf, txt, etc.)
    pub doc_type: String,
    /// Timestamp when added
    pub added_at: chrono::DateTime<chrono::Utc>,
    /// Additional metadata
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Search result
#[derive(Debug, Clone)]
pub struct SearchResult {
    /// The matching embedding
    pub embedding: DocumentEmbedding,
    /// Similarity score
    pub score: f32,
}

impl VectorStore {
    /// Create a new vector store with default limits
    pub fn new() -> Self {
        Self::with_limits(100_000, 512 * 1024 * 1024) // 100k embeddings, 512MB
    }

    /// Create a new vector store with custom limits
    pub fn with_limits(max_embeddings: usize, max_memory_bytes: usize) -> Self {
        Self {
            embeddings: Vec::new(),
            documents: HashMap::new(),
            store_dir: None,
            max_embeddings,
            max_memory_bytes,
            current_memory_bytes: 0,
        }
    }

    /// Estimate memory usage of an embedding
    fn estimate_embedding_size(embedding: &DocumentEmbedding) -> usize {
        // Rough estimate: vector (4 bytes per float) + text + overhead
        embedding.embedding.len() * 4 + embedding.text.len() * 2 + 256
    }

    /// Check if adding an embedding would exceed limits
    fn would_exceed_limits(&self, embedding: &DocumentEmbedding) -> bool {
        let embedding_size = Self::estimate_embedding_size(embedding);
        self.embeddings.len() >= self.max_embeddings
            || self.current_memory_bytes + embedding_size > self.max_memory_bytes
    }

    /// Enforce memory limits by removing oldest embeddings if needed
    fn enforce_limits(&mut self) {
        // Remove embeddings if we exceed count limit
        while self.embeddings.len() > self.max_embeddings {
            let removed = self.embeddings.remove(0);
            self.current_memory_bytes = self
                .current_memory_bytes
                .saturating_sub(Self::estimate_embedding_size(&removed));
        }

        // Remove embeddings if we exceed memory limit (remove oldest first)
        while self.current_memory_bytes > self.max_memory_bytes && !self.embeddings.is_empty() {
            let removed = self.embeddings.remove(0);
            self.current_memory_bytes = self
                .current_memory_bytes
                .saturating_sub(Self::estimate_embedding_size(&removed));
        }
    }

    /// Get current memory usage in MB
    pub fn memory_usage_mb(&self) -> f64 {
        self.current_memory_bytes as f64 / (1024.0 * 1024.0)
    }

    /// Get current memory usage percentage
    pub fn memory_usage_percent(&self) -> f64 {
        (self.current_memory_bytes as f64 / self.max_memory_bytes as f64) * 100.0
    }

    /// Create a vector store with persistence
    pub fn with_persistence<P: AsRef<Path>>(store_dir: P) -> Result<Self> {
        let dir = store_dir.as_ref().to_string_lossy().to_string();

        // Create directory if it doesn't exist
        fs::create_dir_all(&dir)
            .with_context(|| format!("Failed to create vector store directory: {}", dir))?;

        let mut store = Self {
            embeddings: Vec::new(),
            documents: HashMap::new(),
            store_dir: Some(dir),
            max_embeddings: 100_000,
            max_memory_bytes: 512 * 1024 * 1024,
            current_memory_bytes: 0,
        };

        // Load existing data
        store.load()?;

        Ok(store)
    }

    /// Add a document embedding to the store with memory limit enforcement
    pub fn add_embedding(&mut self, embedding: DocumentEmbedding) {
        let embedding_size = Self::estimate_embedding_size(&embedding);

        // Check if this would exceed limits
        if self.would_exceed_limits(&embedding) {
            // Enforce limits by removing oldest embeddings
            self.enforce_limits();
        }

        self.embeddings.push(embedding);
        self.current_memory_bytes += embedding_size;
    }

    /// Add multiple embeddings at once with memory limit enforcement
    pub fn add_embeddings(&mut self, embeddings: Vec<DocumentEmbedding>) {
        // Sort by some criteria (e.g., importance score) if available
        // For now, just add them in order, enforcing limits

        for embedding in embeddings {
            self.add_embedding(embedding);
        }
    }

    /// Register a document
    pub fn add_document(&mut self, metadata: DocumentMetadata) {
        self.documents.insert(metadata.id.clone(), metadata);
    }

    /// Search for similar embeddings
    pub fn search(&self, query_embedding: &[f32], top_k: usize) -> Result<Vec<SearchResult>> {
        let mut results = Vec::new();

        for embedding in &self.embeddings {
            let similarity =
                VectorOps::cosine_similarity(query_embedding, &embedding.embedding).unwrap_or(0.0);

            if similarity > 0.0 {
                // Only include positive similarities
                results.push(SearchResult {
                    embedding: embedding.clone(),
                    score: similarity,
                });
            }
        }

        // Sort by similarity (descending)
        results.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // Return top_k results
        Ok(results.into_iter().take(top_k).collect())
    }

    /// Search with minimum similarity threshold
    pub fn search_with_threshold(
        &self,
        query_embedding: &[f32],
        top_k: usize,
        min_similarity: f32,
    ) -> Result<Vec<SearchResult>> {
        let mut results = self.search(query_embedding, top_k)?;
        results.retain(|r| r.score >= min_similarity);
        Ok(results)
    }

    /// Get all embeddings for a document
    pub fn get_document_embeddings(&self, document_id: &str) -> Vec<&DocumentEmbedding> {
        self.embeddings
            .iter()
            .filter(|e| e.document_id == document_id)
            .collect()
    }

    /// Get document metadata
    pub fn get_document(&self, document_id: &str) -> Option<&DocumentMetadata> {
        self.documents.get(document_id)
    }

    /// List all documents
    pub fn list_documents(&self) -> Vec<&DocumentMetadata> {
        self.documents.values().collect()
    }

    /// Remove a document and all its embeddings
    pub fn remove_document(&mut self, document_id: &str) -> Result<usize> {
        let initial_count = self.embeddings.len();

        // Remove embeddings
        self.embeddings.retain(|e| e.document_id != document_id);

        // Remove document metadata
        self.documents.remove(document_id);

        let removed_count = initial_count - self.embeddings.len();

        // Save changes
        self.save()?;

        Ok(removed_count)
    }

    /// Get store statistics
    pub fn stats(&self) -> VectorStoreStats {
        VectorStoreStats {
            total_embeddings: self.embeddings.len(),
            total_documents: self.documents.len(),
            storage_size: self.calculate_storage_size(),
        }
    }

    /// Save store to disk
    pub fn save(&self) -> Result<()> {
        if let Some(ref dir) = self.store_dir {
            // Save embeddings
            let embeddings_path = Path::new(dir).join("embeddings.json");
            let embeddings_json = serde_json::to_string_pretty(&self.embeddings)?;
            fs::write(embeddings_path, embeddings_json)?;

            // Save documents
            let documents_path = Path::new(dir).join("documents.json");
            let documents_json = serde_json::to_string_pretty(&self.documents)?;
            fs::write(documents_path, documents_json)?;
        }
        Ok(())
    }

    /// Load store from disk
    fn load(&mut self) -> Result<()> {
        if let Some(ref dir) = self.store_dir {
            // Load embeddings
            let embeddings_path = Path::new(dir).join("embeddings.json");
            if embeddings_path.exists() {
                let embeddings_json = fs::read_to_string(embeddings_path)?;
                self.embeddings = serde_json::from_str(&embeddings_json)?;
            }

            // Load documents
            let documents_path = Path::new(dir).join("documents.json");
            if documents_path.exists() {
                let documents_json = fs::read_to_string(documents_path)?;
                self.documents = serde_json::from_str(&documents_json)?;
            }
        }
        Ok(())
    }

    /// Calculate storage size (approximate)
    fn calculate_storage_size(&self) -> usize {
        let embeddings_size = self.embeddings.len() * 1536 * 4; // 1536 dims * 4 bytes per f32
        let text_size: usize = self.embeddings.iter().map(|e| e.text.len()).sum();
        embeddings_size + text_size
    }
}

/// Vector store statistics
#[derive(Debug, Clone)]
pub struct VectorStoreStats {
    /// Total number of embeddings
    pub total_embeddings: usize,
    /// Total number of documents
    pub total_documents: usize,
    /// Approximate storage size in bytes
    pub storage_size: usize,
}

impl DocumentMetadata {
    /// Create new document metadata
    pub fn new(id: String, title: String, source: String, doc_type: String) -> Self {
        Self {
            id,
            title,
            source,
            doc_type,
            added_at: chrono::Utc::now(),
            metadata: HashMap::new(),
        }
    }
}

/// Builder for vector store
pub struct VectorStoreBuilder {
    store_dir: Option<String>,
}

impl VectorStoreBuilder {
    /// Create a new builder
    pub fn new() -> Self {
        Self { store_dir: None }
    }

    /// Set store directory
    pub fn with_store_dir<P: AsRef<Path>>(mut self, dir: P) -> Self {
        self.store_dir = Some(dir.as_ref().to_string_lossy().to_string());
        self
    }

    /// Build the vector store
    pub fn build(self) -> Result<VectorStore> {
        match self.store_dir {
            Some(dir) => VectorStore::with_persistence(dir),
            None => Ok(VectorStore::new()),
        }
    }
}

impl Default for VectorStoreBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vector_store_basic() {
        let mut store = VectorStore::new();

        // Add a document
        let doc_meta = DocumentMetadata::new(
            "doc1".to_string(),
            "Test Document".to_string(),
            "test.txt".to_string(),
            "txt".to_string(),
        );
        store.add_document(doc_meta);

        // Add an embedding
        let embedding = DocumentEmbedding::new(
            "Test content".to_string(),
            vec![1.0, 0.0, 0.0],
            "doc1".to_string(),
            0,
        );
        store.add_embedding(embedding);

        // Check stats
        let stats = store.stats();
        assert_eq!(stats.total_documents, 1);
        assert_eq!(stats.total_embeddings, 1);
    }

    #[test]
    fn test_vector_search() {
        let mut store = VectorStore::new();

        // Add some embeddings
        let items = vec![
            (
                "The quick brown fox jumps over the lazy dog",
                vec![1.0, 0.0, 0.0],
            ),
            (
                "Machine learning is a subset of artificial intelligence",
                vec![0.0, 1.0, 0.0],
            ),
            (
                "Rust is a systems programming language",
                vec![0.0, 0.0, 1.0],
            ),
            (
                "Embeddings represent text as numerical vectors",
                vec![0.0, 0.8, 0.2],
            ),
        ];

        for (i, (text, embedding)) in items.into_iter().enumerate() {
            let doc_embedding =
                DocumentEmbedding::new(text.to_string(), embedding, format!("doc_{}", i), 0);
            store.add_embedding(doc_embedding);
        }

        // Search for similar content
        let query_embedding = vec![0.0, 1.0, 0.0];

        let results = store.search(&query_embedding, 2).unwrap();
        assert!(!results.is_empty());
        assert!(results[0].score > 0.0);

        // The result about machine learning should be ranked highest
        assert!(results[0]
            .embedding
            .text
            .to_lowercase()
            .contains("machine learning"));
    }
}
