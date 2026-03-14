//! SQLite-based vector store for RAG

use crate::error::{Result, StarlightError};
use crate::rag::embedding::DocumentEmbedding;
use crate::rag::embedding::VectorOps;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::{Row, SqlitePool};
use std::collections::HashMap;

/// SQLite-based vector store
pub struct SqliteVectorStore {
    /// SQLite connection pool
    pool: SqlitePool,
    /// Session ID for this store
    session_id: String,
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

impl SqliteVectorStore {
    /// Create a new SQLite vector store
    pub async fn new(pool: SqlitePool, session_id: String) -> Result<Self> {
        let store = Self { pool, session_id };

        // Initialize tables
        store.initialize().await?;

        Ok(store)
    }

    /// Initialize database tables
    async fn initialize(&self) -> Result<()> {
        // Create documents table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS documents (
                id TEXT PRIMARY KEY,
                session_id TEXT NOT NULL,
                title TEXT NOT NULL,
                source TEXT NOT NULL,
                doc_type TEXT NOT NULL,
                added_at TEXT NOT NULL,
                metadata TEXT DEFAULT '{}',
                FOREIGN KEY (session_id) REFERENCES sessions (id) ON DELETE CASCADE
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        // Create embeddings table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS embeddings (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                document_id TEXT NOT NULL,
                chunk_index INTEGER NOT NULL,
                text TEXT NOT NULL,
                embedding BLOB NOT NULL,
                created_at TEXT NOT NULL,
                FOREIGN KEY (document_id) REFERENCES documents (id) ON DELETE CASCADE
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        // Create indexes for better performance
        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_embeddings_document_id ON embeddings (document_id)",
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_documents_session_id ON documents (session_id)",
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Add a document with its embeddings
    pub async fn add_document(&self, doc: DocumentMetadata) -> Result<()> {
        let metadata_json = serde_json::to_string(&doc.metadata)?;

        sqlx::query(
            r#"
            INSERT OR REPLACE INTO documents (id, session_id, title, source, doc_type, added_at, metadata)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&doc.id)
        .bind(&self.session_id)
        .bind(&doc.title)
        .bind(&doc.source)
        .bind(&doc.doc_type)
        .bind(doc.added_at.to_rfc3339())
        .bind(metadata_json)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Add embeddings for a document
    pub async fn add_embeddings(
        &self,
        document_id: &str,
        embeddings: &[DocumentEmbedding],
    ) -> Result<()> {
        for embedding in embeddings {
            // Serialize embedding vector as bytes
            let embedding_bytes = self.serialize_vector(&embedding.embedding)?;

            sqlx::query(
                r#"
                INSERT OR REPLACE INTO embeddings (document_id, chunk_index, text, embedding, created_at)
                VALUES (?, ?, ?, ?, ?)
                "#,
            )
            .bind(document_id)
            .bind(embedding.chunk_index as i32)
            .bind(&embedding.text)
            .bind(embedding_bytes)
            .bind(Utc::now().to_rfc3339())
            .execute(&self.pool)
            .await?;
        }

        Ok(())
    }

    /// Search for similar embeddings
    pub async fn search(&self, query_vector: &[f32], limit: usize) -> Result<Vec<SearchResult>> {
        let query_bytes = self.serialize_vector(query_vector)?;

        let rows = sqlx::query(
            r#"
            SELECT
                e.text,
                e.chunk_index,
                e.embedding,
                d.id as document_id,
                d.title,
                d.source,
                d.doc_type,
                d.added_at,
                d.metadata
            FROM embeddings e
            JOIN documents d ON e.document_id = d.id
            WHERE d.session_id = ?
            ORDER BY ABS(embedding - ?) ASC
            LIMIT ?
            "#,
        )
        .bind(&self.session_id)
        .bind(&query_bytes)
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await?;

        let mut results = Vec::new();
        for row in rows {
            let embedding_bytes: Vec<u8> = row.get("embedding");
            let stored_vector = self.deserialize_vector(&embedding_bytes)?;

            let score = VectorOps::cosine_similarity(query_vector, &stored_vector).unwrap_or(0.0);

            let metadata: serde_json::Value = row.get("metadata");
            let metadata_map = if let serde_json::Value::Object(obj) = metadata {
                obj.into_iter()
                    .filter_map(|(k, v)| {
                        if let Ok(value) = serde_json::from_value(v) {
                            Some((k, value))
                        } else {
                            None
                        }
                    })
                    .collect()
            } else {
                HashMap::new()
            };

            results.push(SearchResult {
                embedding: DocumentEmbedding {
                    text: row.get("text"),
                    embedding: stored_vector,
                    document_id: row.get("document_id"),
                    chunk_index: row.get::<i32, _>("chunk_index") as usize,
                    metadata: metadata_map,
                },
                score,
            });
        }

        Ok(results)
    }

    /// Search with similarity threshold
    pub async fn search_with_threshold(
        &self,
        query_vector: &[f32],
        limit: usize,
        min_similarity: f32,
    ) -> Result<Vec<SearchResult>> {
        let mut all_results = self.search(query_vector, limit * 2).await?; // Get more to filter

        // Filter by similarity threshold
        all_results.retain(|r| r.score >= min_similarity);

        // Limit results
        all_results.truncate(limit);

        Ok(all_results)
    }

    /// Get document metadata
    pub async fn get_document(&self, document_id: &str) -> Option<DocumentMetadata> {
        let row = sqlx::query(
            r#"
            SELECT id, title, source, doc_type, added_at, metadata
            FROM documents
            WHERE id = ? AND session_id = ?
            "#,
        )
        .bind(document_id)
        .bind(&self.session_id)
        .fetch_optional(&self.pool)
        .await
        .ok()??;

        let metadata: serde_json::Value = row.get("metadata");
        let metadata_map = if let serde_json::Value::Object(obj) = metadata {
            obj.into_iter()
                .filter_map(|(k, v)| {
                    if let Ok(value) = serde_json::from_value(v) {
                        Some((k, value))
                    } else {
                        None
                    }
                })
                .collect()
        } else {
            HashMap::new()
        };

        Some(DocumentMetadata {
            id: row.get("id"),
            title: row.get("title"),
            source: row.get("source"),
            doc_type: row.get("doc_type"),
            added_at: chrono::DateTime::parse_from_rfc3339(row.get("added_at"))
                .unwrap_or_else(|_| Utc::now().into())
                .with_timezone(&Utc),
            metadata: metadata_map,
        })
    }

    /// List all documents
    pub async fn list_documents(&self) -> Vec<DocumentMetadata> {
        let rows = sqlx::query(
            r#"
            SELECT id, title, source, doc_type, added_at, metadata
            FROM documents
            WHERE session_id = ?
            ORDER BY added_at DESC
            "#,
        )
        .bind(&self.session_id)
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();

        let mut documents = Vec::new();
        for row in rows {
            let metadata: serde_json::Value = row.get("metadata");
            let metadata_map = if let serde_json::Value::Object(obj) = metadata {
                obj.into_iter()
                    .filter_map(|(k, v)| {
                        if let Ok(value) = serde_json::from_value(v) {
                            Some((k, value))
                        } else {
                            None
                        }
                    })
                    .collect()
            } else {
                HashMap::new()
            };

            documents.push(DocumentMetadata {
                id: row.get("id"),
                title: row.get("title"),
                source: row.get("source"),
                doc_type: row.get("doc_type"),
                added_at: chrono::DateTime::parse_from_rfc3339(row.get("added_at"))
                    .unwrap_or_else(|_| Utc::now().into())
                    .with_timezone(&Utc),
                metadata: metadata_map,
            });
        }

        documents
    }

    /// Delete a document and all its embeddings
    pub async fn delete_document(&self, document_id: &str) -> Result<()> {
        sqlx::query("DELETE FROM documents WHERE id = ? AND session_id = ?")
            .bind(document_id)
            .bind(&self.session_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    /// Get statistics about the vector store
    pub async fn get_stats(&self) -> Result<VectorStoreStats> {
        let doc_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM documents WHERE session_id = ?")
                .bind(&self.session_id)
                .fetch_one(&self.pool)
                .await?;

        let embedding_count: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*)
            FROM embeddings e
            JOIN documents d ON e.document_id = d.id
            WHERE d.session_id = ?
            "#,
        )
        .bind(&self.session_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(VectorStoreStats {
            document_count: doc_count as usize,
            embedding_count: embedding_count as usize,
        })
    }

    /// Serialize vector to bytes
    fn serialize_vector(&self, vector: &[f32]) -> Result<Vec<u8>> {
        // Simple serialization: each f32 as 4 bytes
        let mut bytes = Vec::with_capacity(vector.len() * 4);
        for &value in vector {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        Ok(bytes)
    }

    /// Deserialize bytes to vector
    fn deserialize_vector(&self, bytes: &[u8]) -> Result<Vec<f32>> {
        if !bytes.len().is_multiple_of(4) {
            return Err(StarlightError::InternalError(
                "Invalid embedding data length".to_string(),
            ));
        }

        let mut vector = Vec::with_capacity(bytes.len() / 4);
        for chunk in bytes.chunks_exact(4) {
            let value = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            vector.push(value);
        }

        Ok(vector)
    }
}

/// Vector store statistics
#[derive(Debug, Clone)]
pub struct VectorStoreStats {
    pub document_count: usize,
    pub embedding_count: usize,
}
