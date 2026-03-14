//! SQLite storage module for session persistence
//!
//! This module provides SQLite-based storage for sessions, messages,
//! memory slots, and PDF metadata, replacing the JSON file storage.

pub mod migration;
pub mod sqlite;

pub use migration::{MigrationManager, MigrationResult};
pub use sqlite::SqliteStorage;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Storage configuration
#[derive(Debug, Clone)]
pub struct StorageConfig {
    /// Database file path
    pub db_path: String,
    /// Maximum number of sessions to keep in memory cache
    pub cache_size: usize,
    /// Enable WAL mode for better concurrent access
    pub enable_wal: bool,
    /// Connection pool configuration
    pub pool_config: PoolConfig,
}

/// Connection pool configuration
#[derive(Debug, Clone)]
pub struct PoolConfig {
    /// Maximum number of connections in the pool
    pub max_connections: u32,
    /// Minimum number of connections in the pool
    pub min_connections: u32,
    /// Connection timeout in seconds
    pub connect_timeout: u64,
    /// Idle timeout in seconds
    pub idle_timeout: u64,
    /// Maximum lifetime of a connection in seconds
    pub max_lifetime: Option<u64>,
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            db_path: "chat_logs/starlight.db".to_string(),
            cache_size: 10,
            enable_wal: true,
            pool_config: PoolConfig::default(),
        }
    }
}

impl Default for PoolConfig {
    fn default() -> Self {
        Self {
            max_connections: 10,
            min_connections: 1,
            connect_timeout: 30,
            idle_timeout: 600,
            max_lifetime: Some(3600),
        }
    }
}

/// Storage trait for different backends
#[async_trait::async_trait]
pub trait Storage: Send + Sync {
    /// Initialize the storage backend
    async fn initialize(&self) -> Result<()>;

    /// Close the storage backend
    async fn close(&self) -> Result<()>;

    /// Create a new session
    async fn create_session(&self, session: &SessionData) -> Result<()>;

    /// Update an existing session
    async fn update_session(&self, session: &SessionData) -> Result<()>;

    /// Get session by ID
    async fn get_session(&self, session_id: &str) -> Result<Option<SessionData>>;

    /// List all sessions
    async fn list_sessions(&self, limit: Option<usize>) -> Result<Vec<SessionInfo>>;

    /// Delete a session
    async fn delete_session(&self, session_id: &str) -> Result<()>;

    /// Add a message to a session
    async fn add_message(&self, session_id: &str, message: &MessageData) -> Result<()>;

    /// Get messages for a session
    async fn get_messages(
        &self,
        session_id: &str,
        limit: Option<usize>,
    ) -> Result<Vec<MessageData>>;

    /// Set memory slot for a session
    async fn set_memory_slot(&self, session_id: &str, slot: u32, content: &str) -> Result<()>;

    /// Get memory slot for a session
    async fn get_memory_slot(&self, session_id: &str, slot: u32) -> Result<Option<String>>;

    /// Add PDF metadata to a session
    async fn add_pdf(&self, session_id: &str, pdf: &PdfData) -> Result<()>;

    /// Get PDFs for a session
    async fn get_pdfs(&self, session_id: &str) -> Result<Vec<PdfData>>;

    /// Remove a PDF from a session
    async fn remove_pdf(&self, session_id: &str, pdf_id: &str) -> Result<()>;
}

/// Session data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionData {
    pub id: String,
    pub title: String,
    pub provider: String,
    pub model: String,
    pub system_prompt: Option<String>,
    pub compressed_summary: Option<String>,
    pub full_history_before_compress: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub metadata: serde_json::Value,
}

/// Session information for listing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    pub id: String,
    pub title: String,
    pub provider: String,
    pub model: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub message_count: usize,
    pub pdf_count: usize,
}

/// Message data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageData {
    pub id: Option<String>,
    pub session_id: String,
    pub role: String,
    pub content: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub metadata: serde_json::Value,
}

/// PDF data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfData {
    pub id: String,
    pub session_id: String,
    pub filename: String,
    pub filepath: String,
    pub size: u64,
    pub page_count: Option<u32>,
    pub word_count: Option<u32>,
    pub chunk_count: Option<u32>,
    pub embedding_model: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub metadata: serde_json::Value,
}

/// Factory function to create storage backend
pub async fn create_storage(config: StorageConfig) -> Result<Box<dyn Storage>> {
    // Ensure the directory exists
    if let Some(parent) = Path::new(&config.db_path).parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    let storage = SqliteStorage::new(config).await?;
    Ok(Box::new(storage))
}
