//! SQLite storage implementation

use super::{MessageData, PdfData, SessionData, SessionInfo, Storage, StorageConfig};
use anyhow::Result;
use chrono::DateTime;
use sqlx::{sqlite::SqliteConnectOptions, Row, SqlitePool};
use std::path::Path;
use std::time::Duration;
use uuid::Uuid;

/// SQLite storage implementation
pub struct SqliteStorage {
    pool: SqlitePool,
}

impl SqliteStorage {
    /// Create a new SQLite storage instance
    pub async fn new(config: StorageConfig) -> Result<Self> {
        // Ensure database directory exists
        if let Some(parent) = Path::new(&config.db_path).parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        // Configure connection options
        let mut options = SqliteConnectOptions::new()
            .filename(&config.db_path)
            .create_if_missing(true);

        if config.enable_wal {
            options = options.journal_mode(sqlx::sqlite::SqliteJournalMode::Wal);
        }

        // Create connection pool with enhanced configuration
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(config.pool_config.max_connections)
            .min_connections(config.pool_config.min_connections)
            .idle_timeout(Duration::from_secs(config.pool_config.idle_timeout))
            .max_lifetime(config.pool_config.max_lifetime.map(Duration::from_secs))
            .connect_with(options)
            .await?;

        let storage = Self { pool };

        // Initialize database schema
        storage.initialize().await?;

        Ok(storage)
    }

    /// Run database migrations
    async fn migrate(&self) -> Result<()> {
        // Create sessions table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS sessions (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                provider TEXT NOT NULL,
                model TEXT NOT NULL,
                system_prompt TEXT,
                compressed_summary TEXT,
                full_history_before_compress TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                metadata TEXT DEFAULT '{}'
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        // Add missing columns for compression support (if they don't exist)
        sqlx::query("ALTER TABLE sessions ADD COLUMN compressed_summary TEXT")
            .execute(&self.pool)
            .await
            .ok(); // Ignore error if column already exists

        sqlx::query("ALTER TABLE sessions ADD COLUMN full_history_before_compress TEXT")
            .execute(&self.pool)
            .await
            .ok(); // Ignore error if column already exists

        // Create messages table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS messages (
                id TEXT PRIMARY KEY,
                session_id TEXT NOT NULL,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                timestamp TEXT NOT NULL,
                metadata TEXT DEFAULT '{}',
                FOREIGN KEY (session_id) REFERENCES sessions (id) ON DELETE CASCADE
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        // Create memory slots table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS memory_slots (
                session_id TEXT NOT NULL,
                slot INTEGER NOT NULL,
                content TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                PRIMARY KEY (session_id, slot),
                FOREIGN KEY (session_id) REFERENCES sessions (id) ON DELETE CASCADE
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        // Create PDFs table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS pdfs (
                id TEXT PRIMARY KEY,
                session_id TEXT NOT NULL,
                filename TEXT NOT NULL,
                filepath TEXT NOT NULL,
                size INTEGER NOT NULL,
                page_count INTEGER,
                word_count INTEGER,
                chunk_count INTEGER,
                embedding_model TEXT,
                created_at TEXT NOT NULL,
                metadata TEXT DEFAULT '{}',
                FOREIGN KEY (session_id) REFERENCES sessions (id) ON DELETE CASCADE
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        // Create indexes for better performance
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_messages_session_id ON messages (session_id)")
            .execute(&self.pool)
            .await?;

        sqlx::query("CREATE INDEX IF NOT EXISTS idx_messages_timestamp ON messages (timestamp)")
            .execute(&self.pool)
            .await?;

        sqlx::query("CREATE INDEX IF NOT EXISTS idx_pdfs_session_id ON pdfs (session_id)")
            .execute(&self.pool)
            .await?;

        sqlx::query("CREATE INDEX IF NOT EXISTS idx_sessions_updated_at ON sessions (updated_at)")
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}

#[async_trait::async_trait]
impl Storage for SqliteStorage {
    async fn initialize(&self) -> Result<()> {
        self.migrate().await?;
        Ok(())
    }

    async fn close(&self) -> Result<()> {
        self.pool.close().await;
        Ok(())
    }

    async fn create_session(&self, session: &SessionData) -> Result<()> {
        let metadata_json = serde_json::to_string(&session.metadata)?;

        sqlx::query(
            r#"
            INSERT INTO sessions (id, title, provider, model, system_prompt, created_at, updated_at, metadata)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&session.id)
        .bind(&session.title)
        .bind(&session.provider)
        .bind(&session.model)
        .bind(&session.system_prompt)
        .bind(session.created_at.to_rfc3339())
        .bind(session.updated_at.to_rfc3339())
        .bind(metadata_json)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn update_session(&self, session: &SessionData) -> Result<()> {
        let metadata_json = serde_json::to_string(&session.metadata)?;

        sqlx::query(
            r#"
            UPDATE sessions
            SET title = ?, provider = ?, model = ?, system_prompt = ?, updated_at = ?, metadata = ?
            WHERE id = ?
            "#,
        )
        .bind(&session.title)
        .bind(&session.provider)
        .bind(&session.model)
        .bind(&session.system_prompt)
        .bind(session.updated_at.to_rfc3339())
        .bind(metadata_json)
        .bind(&session.id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get_session(&self, session_id: &str) -> Result<Option<SessionData>> {
        let row = sqlx::query(
            "SELECT id, title, provider, model, system_prompt, created_at, updated_at, metadata FROM sessions WHERE id = ?"
        )
        .bind(session_id)
        .fetch_optional(&self.pool)
        .await?;

        if let Some(row) = row {
            let metadata: serde_json::Value = serde_json::from_str(row.get("metadata"))?;

            Ok(Some(SessionData {
                id: row.get("id"),
                title: row.get("title"),
                provider: row.get("provider"),
                model: row.get("model"),
                system_prompt: row.get("system_prompt"),
                compressed_summary: row.get("compressed_summary"),
                full_history_before_compress: row.get("full_history_before_compress"),
                created_at: DateTime::parse_from_rfc3339(row.get("created_at"))?
                    .with_timezone(&chrono::Utc),
                updated_at: DateTime::parse_from_rfc3339(row.get("updated_at"))?
                    .with_timezone(&chrono::Utc),
                metadata,
            }))
        } else {
            Ok(None)
        }
    }

    async fn list_sessions(&self, limit: Option<usize>) -> Result<Vec<SessionInfo>> {
        let query = if let Some(limit) = limit {
            format!(
                r#"
                SELECT s.id, s.title, s.provider, s.model, s.created_at, s.updated_at,
                       COUNT(m.id) as message_count,
                       COUNT(p.id) as pdf_count
                FROM sessions s
                LEFT JOIN messages m ON s.id = m.session_id
                LEFT JOIN pdfs p ON s.id = p.session_id
                GROUP BY s.id
                ORDER BY s.updated_at DESC
                LIMIT {}
                "#,
                limit
            )
        } else {
            r#"
            SELECT s.id, s.title, s.provider, s.model, s.created_at, s.updated_at,
                   COUNT(m.id) as message_count,
                   COUNT(p.id) as pdf_count
            FROM sessions s
            LEFT JOIN messages m ON s.id = m.session_id
            LEFT JOIN pdfs p ON s.id = p.session_id
            GROUP BY s.id
            ORDER BY s.updated_at DESC
            "#
            .to_string()
        };

        let rows = sqlx::query(&query).fetch_all(&self.pool).await?;

        let mut sessions = Vec::new();
        for row in rows {
            sessions.push(SessionInfo {
                id: row.get("id"),
                title: row.get("title"),
                provider: row.get("provider"),
                model: row.get("model"),
                created_at: DateTime::parse_from_rfc3339(row.get("created_at"))?
                    .with_timezone(&chrono::Utc),
                updated_at: DateTime::parse_from_rfc3339(row.get("updated_at"))?
                    .with_timezone(&chrono::Utc),
                message_count: row.get::<i64, _>("message_count") as usize,
                pdf_count: row.get::<i64, _>("pdf_count") as usize,
            });
        }

        Ok(sessions)
    }

    async fn delete_session(&self, session_id: &str) -> Result<()> {
        sqlx::query("DELETE FROM sessions WHERE id = ?")
            .bind(session_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn add_message(&self, session_id: &str, message: &MessageData) -> Result<()> {
        let message_id = message
            .id
            .clone()
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        let metadata_json = serde_json::to_string(&message.metadata)?;

        sqlx::query(
            r#"
            INSERT OR REPLACE INTO messages (id, session_id, role, content, timestamp, metadata)
            VALUES (?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(message_id)
        .bind(session_id)
        .bind(&message.role)
        .bind(&message.content)
        .bind(message.timestamp.to_rfc3339())
        .bind(metadata_json)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get_messages(
        &self,
        session_id: &str,
        limit: Option<usize>,
    ) -> Result<Vec<MessageData>> {
        let query = if let Some(limit) = limit {
            format!(
                "SELECT id, role, content, timestamp, metadata FROM messages WHERE session_id = ? ORDER BY timestamp ASC LIMIT {}",
                limit
            )
        } else {
            "SELECT id, role, content, timestamp, metadata FROM messages WHERE session_id = ? ORDER BY timestamp ASC".to_string()
        };

        let rows = sqlx::query(&query)
            .bind(session_id)
            .fetch_all(&self.pool)
            .await?;

        let mut messages = Vec::new();
        for row in rows {
            let metadata: serde_json::Value = serde_json::from_str(row.get("metadata"))?;
            messages.push(MessageData {
                id: row.get("id"),
                session_id: session_id.to_string(),
                role: row.get("role"),
                content: row.get("content"),
                timestamp: DateTime::parse_from_rfc3339(row.get("timestamp"))?
                    .with_timezone(&chrono::Utc),
                metadata,
            });
        }

        Ok(messages)
    }

    async fn set_memory_slot(&self, session_id: &str, slot: u32, content: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();

        sqlx::query(
            r#"
            INSERT OR REPLACE INTO memory_slots (session_id, slot, content, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?)
            "#,
        )
        .bind(session_id)
        .bind(slot as i32)
        .bind(content)
        .bind(&now)
        .bind(&now)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get_memory_slot(&self, session_id: &str, slot: u32) -> Result<Option<String>> {
        let row = sqlx::query("SELECT content FROM memory_slots WHERE session_id = ? AND slot = ?")
            .bind(session_id)
            .bind(slot as i32)
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(|r| r.get("content")))
    }

    async fn add_pdf(&self, session_id: &str, pdf: &PdfData) -> Result<()> {
        let metadata_json = serde_json::to_string(&pdf.metadata)?;

        sqlx::query(
            r#"
            INSERT OR REPLACE INTO pdfs (id, session_id, filename, filepath, size, page_count, word_count, chunk_count, embedding_model, created_at, metadata)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&pdf.id)
        .bind(session_id)
        .bind(&pdf.filename)
        .bind(&pdf.filepath)
        .bind(pdf.size as i64)
        .bind(pdf.page_count.map(|p| p as i32))
        .bind(pdf.word_count.map(|w| w as i32))
        .bind(pdf.chunk_count.map(|c| c as i32))
        .bind(&pdf.embedding_model)
        .bind(pdf.created_at.to_rfc3339())
        .bind(metadata_json)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get_pdfs(&self, session_id: &str) -> Result<Vec<PdfData>> {
        let rows = sqlx::query(
            "SELECT id, filename, filepath, size, page_count, word_count, chunk_count, embedding_model, created_at, metadata FROM pdfs WHERE session_id = ? ORDER BY created_at DESC"
        )
        .bind(session_id)
        .fetch_all(&self.pool)
        .await?;

        let mut pdfs = Vec::new();
        for row in rows {
            let metadata: serde_json::Value = serde_json::from_str(row.get("metadata"))?;
            pdfs.push(PdfData {
                id: row.get("id"),
                session_id: session_id.to_string(),
                filename: row.get("filename"),
                filepath: row.get("filepath"),
                size: row.get::<i64, _>("size") as u64,
                page_count: row.get::<Option<i32>, _>("page_count").map(|p| p as u32),
                word_count: row.get::<Option<i32>, _>("word_count").map(|w| w as u32),
                chunk_count: row.get::<Option<i32>, _>("chunk_count").map(|c| c as u32),
                embedding_model: row.get("embedding_model"),
                created_at: DateTime::parse_from_rfc3339(row.get("created_at"))?
                    .with_timezone(&chrono::Utc),
                metadata,
            });
        }

        Ok(pdfs)
    }

    async fn remove_pdf(&self, session_id: &str, pdf_id: &str) -> Result<()> {
        sqlx::query("DELETE FROM pdfs WHERE session_id = ? AND id = ?")
            .bind(session_id)
            .bind(pdf_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

impl SqliteStorage {
    /// Execute multiple operations in a transaction
    pub async fn transaction<F, R>(&self, f: F) -> Result<R>
    where
        F: for<'t> FnOnce(
            &mut sqlx::Transaction<'t, sqlx::Sqlite>,
        ) -> futures::future::BoxFuture<'t, Result<R>>,
        R: Send + 'static,
    {
        let mut tx = self.pool.begin().await?;

        match f(&mut tx).await {
            Ok(result) => {
                tx.commit().await?;
                Ok(result)
            }
            Err(e) => {
                tx.rollback().await?;
                Err(e)
            }
        }
    }

    /// Get pool statistics for monitoring
    pub async fn pool_stats(&self) -> PoolStats {
        let size = self.pool.size();
        let idle = self.pool.num_idle() as u32;
        PoolStats {
            size,
            idle,
            active: size.saturating_sub(idle),
        }
    }

    /// Health check for the database connection
    pub async fn health_check(&self) -> Result<bool> {
        let result: Option<i32> = sqlx::query_scalar("SELECT 1")
            .fetch_optional(&self.pool)
            .await?;
        Ok(result.is_some())
    }
}

/// Pool statistics for monitoring
#[derive(Debug, Clone)]
pub struct PoolStats {
    pub size: u32,
    pub idle: u32,
    pub active: u32,
}
