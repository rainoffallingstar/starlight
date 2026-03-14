//! Migration utilities for converting JSON sessions to SQLite

use super::{MessageData, PdfData, SessionData, Storage};
use anyhow::{Context, Result};
use chrono::Utc;
use serde_json::Value;
use std::fs;
use std::path::Path;

/// Migration manager for JSON to SQLite
pub struct MigrationManager {
    storage: Box<dyn Storage>,
    json_dir: String,
    backup_dir: String,
}

#[derive(Debug)]
pub struct MigrationResult {
    pub sessions_migrated: usize,
    pub messages_migrated: usize,
    pub pdfs_migrated: usize,
    pub errors: Vec<String>,
    pub backup_path: String,
}

impl MigrationManager {
    /// Create a new migration manager
    pub fn new(storage: Box<dyn Storage>, json_dir: String) -> Self {
        let backup_dir = format!("{}_backup_{}", json_dir, Utc::now().timestamp());

        Self {
            storage,
            json_dir,
            backup_dir,
        }
    }

    /// Run the full migration process
    pub async fn migrate(&self) -> Result<MigrationResult> {
        println!("🔄 Starting migration from JSON to SQLite...");

        // Step 1: Backup existing JSON files
        println!("📦 Creating backup of JSON sessions...");
        let backup_path = self.backup_json_files().await?;
        println!("✓ Backup created at: {}", backup_path);

        let mut result = MigrationResult {
            sessions_migrated: 0,
            messages_migrated: 0,
            pdfs_migrated: 0,
            errors: Vec::new(),
            backup_path,
        };

        // Step 2: Read all JSON session files
        println!("📂 Reading JSON session files...");
        let session_files = self.list_json_files().await?;
        println!("✓ Found {} session files", session_files.len());

        // Step 3: Migrate each session
        for (index, file_path) in session_files.iter().enumerate() {
            print!(
                "\r📝 Migrating session {}/{}",
                index + 1,
                session_files.len()
            );

            match self.migrate_session_file(file_path).await {
                Ok((session_count, message_count, pdf_count)) => {
                    result.sessions_migrated += session_count;
                    result.messages_migrated += message_count;
                    result.pdfs_migrated += pdf_count;
                }
                Err(e) => {
                    let error_msg = format!("Failed to migrate {}: {}", file_path, e);
                    result.errors.push(error_msg);
                }
            }
        }

        println!("\n✅ Migration completed!");
        println!("   Sessions migrated: {}", result.sessions_migrated);
        println!("   Messages migrated: {}", result.messages_migrated);
        println!("   PDFs migrated: {}", result.pdfs_migrated);

        if !result.errors.is_empty() {
            println!("   Errors: {}", result.errors.len());
        }

        Ok(result)
    }

    /// Create backup of JSON files
    async fn backup_json_files(&self) -> Result<String> {
        fs::create_dir_all(&self.backup_dir)
            .with_context(|| format!("Failed to create backup directory: {}", self.backup_dir))?;

        let entries = fs::read_dir(&self.json_dir)
            .with_context(|| format!("Failed to read JSON directory: {}", self.json_dir))?;

        for entry in entries {
            let entry = entry.with_context(|| "Failed to read directory entry")?;
            let path = entry.path();

            if path.extension().and_then(|s| s.to_str()) == Some("json") {
                let file_name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown.json");

                let backup_path = Path::new(&self.backup_dir).join(file_name);
                fs::copy(&path, &backup_path)
                    .with_context(|| format!("Failed to backup file: {:?}", path))?;
            }
        }

        Ok(self.backup_dir.clone())
    }

    /// List all JSON session files
    async fn list_json_files(&self) -> Result<Vec<String>> {
        let mut session_files = Vec::new();

        if Path::new(&self.json_dir).exists() {
            let entries = fs::read_dir(&self.json_dir)
                .with_context(|| format!("Failed to read JSON directory: {}", self.json_dir))?;

            for entry in entries {
                let entry = entry.with_context(|| "Failed to read directory entry")?;
                let path = entry.path();

                if path.extension().and_then(|s| s.to_str()) == Some("json") {
                    if let Some(path_str) = path.to_str() {
                        session_files.push(path_str.to_string());
                    }
                }
            }
        }

        session_files.sort();
        Ok(session_files)
    }

    /// Migrate a single session file
    async fn migrate_session_file(&self, file_path: &str) -> Result<(usize, usize, usize)> {
        let content = fs::read_to_string(file_path)
            .with_context(|| format!("Failed to read file: {}", file_path))?;

        let json: Value = serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse JSON in file: {}", file_path))?;

        let mut sessions_migrated = 0;
        let mut messages_migrated = 0;
        let mut pdfs_migrated = 0;

        // Extract session data
        let session_id = json
            .get("session_id")
            .and_then(|v| v.as_str())
            .unwrap_or_else(|| {
                // Generate ID from filename if not present
                Path::new(file_path)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("unknown")
            });

        let title = json
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("Untitled Session")
            .to_string();

        let provider = json
            .get("provider")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        let model = json
            .get("model")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        let system_prompt = json
            .get("system_prompt")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let created_at = json
            .get("created_at")
            .and_then(|v| v.as_str())
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.with_timezone(&chrono::Utc))
            .unwrap_or_else(chrono::Utc::now);

        let updated_at = json
            .get("updated_at")
            .and_then(|v| v.as_str())
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.with_timezone(&chrono::Utc))
            .unwrap_or(created_at);

        let metadata = json
            .get("metadata")
            .cloned()
            .unwrap_or(Value::Object(serde_json::Map::new()));

        // Create session data
        let session_data = SessionData {
            id: session_id.to_string(),
            title,
            provider,
            model,
            system_prompt,
            compressed_summary: None,
            full_history_before_compress: None,
            created_at,
            updated_at,
            metadata,
        };

        // Insert session
        self.storage.create_session(&session_data).await?;
        sessions_migrated += 1;

        // Migrate messages
        if let Some(conversations) = json.get("conversations").and_then(|v| v.as_array()) {
            for (index, msg) in conversations.iter().enumerate() {
                let role = msg
                    .get("role")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown")
                    .to_string();

                let content = msg
                    .get("content")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                let timestamp = msg
                    .get("timestamp")
                    .and_then(|v| v.as_str())
                    .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                    .map(|dt| dt.with_timezone(&chrono::Utc))
                    .unwrap_or_else(|| created_at + chrono::Duration::milliseconds(index as i64));

                let message_data = MessageData {
                    id: None,
                    session_id: session_id.to_string(),
                    role,
                    content,
                    timestamp,
                    metadata: Value::Object(serde_json::Map::new()),
                };

                self.storage.add_message(session_id, &message_data).await?;
                messages_migrated += 1;
            }
        }

        // Migrate PDFs
        if let Some(pdf_vectors) = json.get("pdf_vectors").and_then(|v| v.as_object()) {
            for (pdf_id, pdf_data) in pdf_vectors {
                let filename = pdf_data
                    .get("filename")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown.pdf")
                    .to_string();

                let filepath = json
                    .get("pdfs")
                    .and_then(|v| v.as_object())
                    .and_then(|pdfs| pdfs.get(pdf_id))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                let size = fs::metadata(&filepath).map(|m| m.len()).unwrap_or(0);

                let page_count = pdf_data
                    .get("page_count")
                    .and_then(|v| v.as_u64())
                    .map(|p| p as u32);

                let word_count = pdf_data
                    .get("word_count")
                    .and_then(|v| v.as_u64())
                    .map(|w| w as u32);

                let chunk_count = pdf_data
                    .get("chunk_count")
                    .and_then(|v| v.as_u64())
                    .map(|c| c as u32);

                let embedding_model = pdf_data
                    .get("embedding_model")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());

                let pdf_created_at = pdf_data
                    .get("created_at")
                    .and_then(|v| v.as_str())
                    .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                    .map(|dt| dt.with_timezone(&chrono::Utc))
                    .unwrap_or(created_at);

                let pdf_data = PdfData {
                    id: pdf_id.clone(),
                    session_id: session_id.to_string(),
                    filename,
                    filepath,
                    size,
                    page_count,
                    word_count,
                    chunk_count,
                    embedding_model,
                    created_at: pdf_created_at,
                    metadata: Value::Object(serde_json::Map::new()),
                };

                self.storage.add_pdf(session_id, &pdf_data).await?;
                pdfs_migrated += 1;
            }
        }

        Ok((sessions_migrated, messages_migrated, pdfs_migrated))
    }

    /// Validate migration by comparing data counts
    pub async fn validate(&self) -> Result<bool> {
        println!("🔍 Validating migration...");

        // Count JSON files
        let json_count = self.list_json_files().await?.len();

        // Count SQLite sessions
        let sqlite_sessions = self.storage.list_sessions(None).await?.len();

        if json_count != sqlite_sessions {
            println!(
                "❌ Validation failed: JSON files ({}) != SQLite sessions ({})",
                json_count, sqlite_sessions
            );
            return Ok(false);
        }

        println!("✅ Validation passed: {} sessions migrated", json_count);
        Ok(true)
    }

    /// Rollback migration by restoring from backup
    pub async fn rollback(&self) -> Result<()> {
        println!("⏪ Rolling back migration...");

        if !Path::new(&self.backup_dir).exists() {
            return Err(anyhow::anyhow!(
                "Backup directory not found: {}",
                self.backup_dir
            ));
        }

        // Restore JSON files
        let entries = fs::read_dir(&self.backup_dir)
            .with_context(|| format!("Failed to read backup directory: {}", self.backup_dir))?;

        for entry in entries {
            let entry = entry.with_context(|| "Failed to read backup entry")?;
            let backup_path = entry.path();

            if backup_path.extension().and_then(|s| s.to_str()) == Some("json") {
                let file_name = backup_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .ok_or_else(|| anyhow::anyhow!("Invalid filename: {:?}", backup_path))?;

                let original_path = Path::new(&self.json_dir).join(file_name);
                fs::copy(&backup_path, &original_path)
                    .with_context(|| format!("Failed to restore file: {:?}", backup_path))?;
            }
        }

        println!("✓ JSON files restored from backup");
        Ok(())
    }
}
