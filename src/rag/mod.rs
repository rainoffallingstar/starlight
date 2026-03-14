//! RAG (Retrieval-Augmented Generation) module

pub mod chunker;
pub mod embedding;
pub mod pdf;
pub mod retrieval;
pub mod sqlite_vector_store;
pub mod vector_store;

// Re-export commonly used types
pub use chunker::TextChunker;
pub use embedding::{DocumentEmbedding, EmbeddingService, VectorOps};
pub use pdf::{PdfMetadata, PdfProcessor};
pub use retrieval::{RetrievalConfig, RetrievalResult, RetrievalService, RetrievedChunk};
pub use sqlite_vector_store::{SqliteVectorStore, VectorStoreStats};
pub use vector_store::{DocumentMetadata as VectorDocumentMetadata, SearchResult, VectorStore};
