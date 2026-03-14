//! Session management for Starlight CLI

use crate::config::{ChatMessage, ModelInfo, ProviderOverride};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// PDF vector metadata (R-version compatible session schema)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfVectorInfo {
    pub filename: String,
    pub page_count: Option<u32>,
    pub word_count: Option<u32>,
    pub chunk_count: Option<u32>,
    pub embedding_model: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
}

/// Session data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    /// Unique session identifier
    #[serde(rename = "session_id")]
    pub id: String,
    /// Session title (auto-generated)
    pub title: String,
    /// Messages in this session
    #[serde(rename = "conversations")]
    pub messages: Vec<ChatMessage>,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
    /// Provider used for this session
    pub provider: String,
    /// Model used for this session
    pub model: String,
    /// System prompt for this session
    pub system_prompt: Option<String>,
    /// Compressed summary for history optimization
    pub compressed_summary: Option<String>,
    /// Full history before compression (for restoration)
    pub full_history_before_compress: Option<Vec<ChatMessage>>,
    /// Session metadata
    pub metadata: HashMap<String, serde_json::Value>,
    /// Loaded PDFs for RAG
    #[serde(default)]
    pub pdfs: HashMap<String, String>,
    #[serde(default)]
    pub pdf_vectors: HashMap<String, PdfVectorInfo>,
    /// Image directory for generated images
    pub image_directory: Option<PathBuf>,
    /// Last displayed image info
    pub last_image: Option<ImageInfo>,
    /// Memory slots (e.g. `memory.slot_1`)
    #[serde(default)]
    pub memory: HashMap<String, String>,
    /// Session-level provider override
    #[serde(default)]
    pub provider_override: Option<ProviderOverride>,
}

/// Image information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageInfo {
    /// Image path
    pub path: PathBuf,
    /// Image dimensions
    pub dimensions: (u32, u32),
    /// File size
    pub size: u64,
    /// MIME type
    pub mime_type: String,
    /// Display timestamp
    pub displayed_at: DateTime<Utc>,
}

impl Session {
    /// Create a new session
    pub fn new(provider: String, model: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            title: "New Session".to_string(),
            messages: Vec::new(),
            created_at: now,
            updated_at: now,
            provider,
            model,
            system_prompt: None,
            compressed_summary: None,
            full_history_before_compress: None,
            metadata: HashMap::new(),
            pdfs: HashMap::new(),
            pdf_vectors: HashMap::new(),
            image_directory: None,
            last_image: None,
            memory: HashMap::new(),
            provider_override: None,
        }
    }

    /// Add a message to the session
    pub fn add_message(&mut self, message: ChatMessage) {
        self.messages.push(message);
        self.updated_at = Utc::now();

        // Auto-generate title after first user message
        if self.messages.len() == 1 && self.title == "New Session" {
            self.generate_title();
        }
    }

    /// Generate a title from the first user message
    pub fn generate_title(&mut self) {
        if let Some(user_msg) = self.messages.iter().find(|m| m.role == "user") {
            let content = &user_msg.content;

            // Simple title generation - take first 50 chars
            let title = if content.len() <= 50 {
                content.clone()
            } else {
                // Find a good breaking point
                let mut cutoff = 50;
                while cutoff > 0
                    && !content
                        .chars()
                        .nth(cutoff)
                        .is_some_and(|c| c.is_whitespace() || c.is_ascii_punctuation())
                {
                    cutoff -= 1;
                }
                if cutoff == 0 {
                    cutoff = 50;
                }
                format!("{}...", &content[..cutoff])
            };

            // Clean up the title
            let title = title.lines().next().unwrap_or(&title).trim().to_string();

            if !title.is_empty() {
                self.title = title;
            }
        }
    }

    /// Get session duration
    pub fn duration(&self) -> chrono::Duration {
        self.updated_at - self.created_at
    }

    /// Get message count
    pub fn message_count(&self) -> usize {
        self.messages.len()
    }

    /// Compress history (keep only system messages and last N messages)
    pub fn compress_history(&mut self, keep_last: usize) {
        let system_msgs: Vec<ChatMessage> = self
            .messages
            .iter()
            .filter(|m| m.role == "system")
            .cloned()
            .collect();

        let recent_msgs: Vec<ChatMessage> = self
            .messages
            .iter()
            .rev()
            .take(keep_last)
            .filter(|m| m.role != "system")
            .cloned()
            .collect();

        // Combine system messages with recent messages
        let mut new_messages = system_msgs;
        new_messages.extend(recent_msgs.into_iter().rev());

        self.messages = new_messages;
        self.updated_at = Utc::now();

        // Mark as compressed in metadata
        self.metadata
            .insert("compressed".to_string(), serde_json::Value::Bool(true));
        self.metadata.insert(
            "original_count".to_string(),
            serde_json::Value::Number(serde_json::Number::from(self.messages.len())),
        );
    }

    // PDF Management Methods
    /// Add a PDF to the session
    pub fn add_pdf(&mut self, filepath: PathBuf) -> Result<()> {
        let filename = filepath
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| anyhow::anyhow!("Invalid filename"))?
            .to_string();

        let pdf_id = filename.clone();

        if self.pdfs.contains_key(&pdf_id) {
            return Err(anyhow::anyhow!("PDF '{}' already added", filename));
        }

        // Get file metadata
        let metadata = fs::metadata(&filepath)
            .with_context(|| format!("Failed to read PDF metadata: {}", filepath.display()))?;

        let size = metadata.len();
        let now = Utc::now();

        self.pdfs
            .insert(pdf_id.clone(), filepath.display().to_string());
        self.pdf_vectors.insert(
            pdf_id,
            PdfVectorInfo {
                filename,
                page_count: None,
                word_count: None,
                chunk_count: Some((size / 1024).max(1) as u32),
                embedding_model: None,
                created_at: Some(now),
            },
        );
        self.updated_at = now;

        Ok(())
    }

    /// Remove a PDF from the session
    pub fn remove_pdf(&mut self, filename: &str) -> bool {
        let removed = self.pdfs.remove(filename).is_some();
        let _ = self.pdf_vectors.remove(filename);
        if removed {
            self.updated_at = Utc::now();
        }
        removed
    }

    /// Get list of PDF filenames
    pub fn list_pdfs(&self) -> Vec<&str> {
        self.pdf_vectors
            .values()
            .map(|pdf| pdf.filename.as_str())
            .collect()
    }

    // Image Management Methods
    /// Set image directory
    pub fn set_image_directory(&mut self, dir: PathBuf) {
        self.image_directory = Some(dir);
        self.updated_at = Utc::now();
    }

    /// Get image directory
    pub fn get_image_directory(&self) -> Option<&PathBuf> {
        self.image_directory.as_ref()
    }

    /// Set last displayed image info
    pub fn set_last_image(&mut self, image_info: ImageInfo) {
        self.last_image = Some(image_info);
        self.updated_at = Utc::now();
    }

    /// Get last displayed image info
    pub fn get_last_image(&self) -> Option<&ImageInfo> {
        self.last_image.as_ref()
    }

    // Memory Management Methods
    /// Set a memory slot
    pub fn set_memory(&mut self, slot: String, content: String) {
        let now = Utc::now();
        let key = format!("slot_{}", slot);
        self.memory.insert(key, content);
        self.updated_at = now;
    }

    /// Get a memory slot
    pub fn get_memory(&self, slot: &str) -> Option<&str> {
        let key = format!("slot_{}", slot);
        self.memory.get(&key).map(String::as_str)
    }

    /// Delete a memory slot
    pub fn delete_memory(&mut self, slot: &str) -> bool {
        let key = format!("slot_{}", slot);
        if self.memory.remove(&key).is_some() {
            self.updated_at = Utc::now();
            true
        } else {
            false
        }
    }

    /// List all memory slots
    pub fn list_memory_slots(&self) -> Vec<&str> {
        self.memory.keys().map(|k| k.as_str()).collect()
    }

    /// Clear conversation history (keep system prompt if exists)
    pub fn clear_history(&mut self) {
        let system_prompt = self
            .messages
            .iter()
            .find(|msg| msg.role == "system")
            .cloned();

        self.messages.clear();
        self.updated_at = Utc::now();

        // Restore system prompt if it existed
        if let Some(prompt) = system_prompt {
            self.messages.push(prompt);
        }

        // Mark as cleared in metadata
        self.metadata
            .insert("history_cleared".to_string(), serde_json::Value::Bool(true));
        self.metadata.insert(
            "cleared_at".to_string(),
            serde_json::Value::String(Utc::now().to_rfc3339()),
        );
    }

    /// Clear all data including images, PDFs, and memory (but keep basic session info)
    pub fn clear_all(&mut self) {
        let system_prompt = self
            .messages
            .iter()
            .find(|msg| msg.role == "system")
            .cloned();

        self.messages.clear();
        self.pdfs.clear();
        self.pdf_vectors.clear();
        self.memory.clear();
        self.image_directory = None;
        self.last_image = None;
        self.updated_at = Utc::now();

        // Restore system prompt if it existed
        if let Some(prompt) = system_prompt {
            self.messages.push(prompt);
        }

        // Mark as cleared in metadata
        self.metadata
            .insert("all_cleared".to_string(), serde_json::Value::Bool(true));
        self.metadata.insert(
            "cleared_at".to_string(),
            serde_json::Value::String(Utc::now().to_rfc3339()),
        );
    }

    /// Get pending images count (for R version compatibility)
    pub fn pending_images_count(&self) -> usize {
        // In current implementation, images are handled differently than R version
        // This is a placeholder for R version compatibility
        if self.last_image.is_some() {
            1
        } else {
            0
        }
    }

    /// Check if session has a provider override
    pub fn has_provider_override(&self) -> bool {
        self.provider_override.is_some()
    }

    /// Get the current provider override
    pub fn get_provider_override(&self) -> Option<ProviderOverride> {
        self.provider_override.clone()
    }

    /// Set a provider override for this session
    pub fn set_provider_override(&mut self, provider_override: ProviderOverride) -> Result<()> {
        self.provider_override = Some(provider_override);
        self.updated_at = Utc::now();

        Ok(())
    }

    /// Clear the provider override for this session
    pub fn clear_provider_override(&mut self) {
        self.provider_override = None;
        self.updated_at = Utc::now();
    }

    /// Get cached models for the current provider
    pub fn get_cached_models(&self) -> Option<Vec<ModelInfo>> {
        let cache_key = format!("cached_models_{}", self.provider);
        self.metadata
            .get(&cache_key)
            .and_then(|value| serde_json::from_value(value.clone()).ok())
    }

    /// Cache models for the current provider
    pub fn cache_models(&mut self, models: Vec<ModelInfo>) -> Result<()> {
        let cache_key = format!("cached_models_{}", self.provider);
        let json_value =
            serde_json::to_value(&models).context("Failed to serialize cached models")?;

        self.metadata.insert(cache_key, json_value);
        self.metadata.insert(
            "models_cached_at".to_string(),
            serde_json::Value::String(Utc::now().to_rfc3339()),
        );
        self.updated_at = Utc::now();

        Ok(())
    }

    /// Check if cached models are stale (older than 24 hours)
    pub fn are_cached_models_stale(&self) -> bool {
        if let Some(cached_at_str) = self
            .metadata
            .get("models_cached_at")
            .and_then(|v| v.as_str())
        {
            if let Ok(cached_at) = DateTime::parse_from_rfc3339(cached_at_str) {
                let now = Utc::now();
                let duration = now.signed_duration_since(cached_at);
                return duration.num_hours() >= 24;
            }
        }
        true // Assume stale if we can't parse the timestamp
    }

    /// Clear cached models
    pub fn clear_cached_models(&mut self) {
        let cache_key = format!("cached_models_{}", self.provider);
        self.metadata.remove(&cache_key);
        self.metadata.remove("models_cached_at");
        self.updated_at = Utc::now();
    }

    pub fn set_cached_models(&mut self, models: Vec<ModelInfo>) {
        let cache_key = format!("cached_models_{}", self.provider);
        self.metadata
            .insert(cache_key, serde_json::to_value(&models).unwrap_or_default());
        self.metadata.insert(
            "models_cached_at".to_string(),
            serde_json::Value::String(Utc::now().to_rfc3339()),
        );
        self.updated_at = Utc::now();
    }
}

/// Session manager
pub struct SessionManager {
    /// Directory to store sessions
    sessions_dir: PathBuf,
    /// Currently loaded session
    current_session: Option<Session>,
    /// Cache of loaded sessions
    session_cache: HashMap<String, Session>,
}

impl SessionManager {
    /// Create a new session manager
    pub fn new<P: AsRef<Path>>(base_dir: P) -> Result<Self> {
        let sessions_dir = base_dir.as_ref().to_path_buf();

        // Create directory if it doesn't exist
        fs::create_dir_all(&sessions_dir)
            .with_context(|| format!("Failed to create sessions directory: {:?}", sessions_dir))?;

        Ok(Self {
            sessions_dir,
            current_session: None,
            session_cache: HashMap::new(),
        })
    }

    /// Create a new session
    pub fn new_session(&mut self, provider: String, model: String) -> Result<String> {
        let session = Session::new(provider.clone(), model.clone());
        let session_id = session.id.clone();

        // Save to disk
        self.save_session(&session)?;

        // Set as current
        self.current_session = Some(session);

        Ok(session_id)
    }

    /// Get current session
    pub fn current_session(&self) -> Option<&Session> {
        self.current_session.as_ref()
    }

    /// Get mutable current session
    pub fn current_session_mut(&mut self) -> Option<&mut Session> {
        self.current_session.as_mut()
    }

    /// Save current session
    pub fn save_current_session(&mut self) -> Result<()> {
        if let Some(ref session) = self.current_session {
            self.save_session(session)?;
        }
        Ok(())
    }

    /// Save a session to disk
    pub fn save_session(&self, session: &Session) -> Result<()> {
        // Check if CHAT_PREFIX environment variable is set for R version compatibility
        let prefix = std::env::var("CHAT_PREFIX").unwrap_or_else(|_| "chat_".to_string());
        let filename = format!("{}{}.json", prefix, session.id);
        let filepath = self.sessions_dir.join(filename);

        let json = serde_json::to_string_pretty(session).context("Failed to serialize session")?;

        fs::write(filepath, json).context("Failed to write session file")?;

        Ok(())
    }

    /// Load a session by ID
    pub fn load_session(&mut self, session_id: &str) -> Result<()> {
        // Check cache first
        if let Some(session) = self.session_cache.get(session_id) {
            self.current_session = Some(session.clone());
            return Ok(());
        }

        // Check for CHAT_PREFIX environment variable
        let prefix = std::env::var("CHAT_PREFIX").unwrap_or_else(|_| "chat_".to_string());

        // Try with prefix first (for R version compatibility)
        let filename = format!("{}{}.json", prefix, session_id);
        let mut filepath = self.sessions_dir.join(filename);

        // If not found, try without prefix (legacy Rust version)
        if !filepath.exists() && !prefix.is_empty() {
            filepath = self.sessions_dir.join(format!("{}.json", session_id));
        }

        if !filepath.exists() {
            return Err(anyhow::anyhow!("Session not found: {}", session_id));
        }

        let json = fs::read_to_string(&filepath).context("Failed to read session file")?;

        let session: Session =
            serde_json::from_str(&json).context("Failed to parse session JSON")?;

        // Update cache
        self.session_cache
            .insert(session_id.to_string(), session.clone());

        // Set as current
        self.current_session = Some(session);

        Ok(())
    }

    /// List all sessions
    pub fn list_sessions(&self) -> Result<Vec<SessionInfo>> {
        let mut sessions = Vec::new();
        let prefix = std::env::var("CHAT_PREFIX").unwrap_or_else(|_| "chat_".to_string());

        // Track which session IDs we've seen to avoid duplicates
        let mut seen_ids = std::collections::HashSet::new();

        for entry in fs::read_dir(&self.sessions_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().is_some_and(|ext| ext == "json") {
                // Check if this is a valid session file
                let filename = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

                // Skip files that don't match expected pattern
                // They should either start with the prefix (if set) or not have any prefix
                if !prefix.is_empty() && !filename.starts_with(&prefix) {
                    // If prefix is set, we only care about files with the prefix
                    continue;
                }

                let json = fs::read_to_string(&path)?;

                // Just extract the basic info without full deserialization for efficiency
                let v: serde_json::Value = serde_json::from_str(&json)?;

                let id = v
                    .get("session_id")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                let title = v
                    .get("title")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                let created_at = v.get("created_at").and_then(|v| v.as_str());
                let updated_at = v.get("updated_at").and_then(|v| v.as_str());

                if let (Some(id), Some(title), Some(created_at), Some(updated_at)) =
                    (&id, &title, created_at, updated_at)
                {
                    // Avoid duplicate sessions (might have both prefixed and non-prefixed)
                    if seen_ids.contains(id) {
                        continue;
                    }
                    seen_ids.insert(id.clone());

                    let created_at: DateTime<Utc> =
                        created_at.parse().unwrap_or_else(|_| Utc::now());
                    let updated_at: DateTime<Utc> =
                        updated_at.parse().unwrap_or_else(|_| Utc::now());

                    sessions.push(SessionInfo {
                        id: id.to_string(),
                        title: title.to_string(),
                        created_at,
                        updated_at,
                        message_count: v
                            .get("conversations")
                            .and_then(|m| m.as_array())
                            .map(|a| a.len())
                            .unwrap_or(0),
                    });
                }
            }
        }

        // Sort by updated_at (most recent first)
        sessions.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));

        Ok(sessions)
    }

    /// Delete a session
    pub fn delete_session(&mut self, session_id: &str) -> Result<()> {
        // Check for CHAT_PREFIX environment variable
        let prefix = std::env::var("CHAT_PREFIX").unwrap_or_else(|_| "chat_".to_string());

        // Try with prefix first (for R version compatibility)
        let filename = format!("{}{}.json", prefix, session_id);
        let mut filepath = self.sessions_dir.join(filename);

        // If not found, try without prefix (legacy Rust version)
        if !filepath.exists() && !prefix.is_empty() {
            filepath = self.sessions_dir.join(format!("{}.json", session_id));
        }

        fs::remove_file(&filepath).context("Failed to delete session file")?;

        // Remove from cache
        self.session_cache.remove(session_id);

        // Clear current session if it was the deleted one
        if let Some(ref current) = self.current_session {
            if current.id == session_id {
                self.current_session = None;
            }
        }

        Ok(())
    }

    /// Get sessions directory path
    pub fn sessions_dir(&self) -> &Path {
        &self.sessions_dir
    }
}

/// Session information for listing
#[derive(Debug)]
pub struct SessionInfo {
    pub id: String,
    pub title: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub message_count: usize,
}

impl SessionInfo {
    /// Format duration since last update
    pub fn last_activity(&self) -> String {
        let now = Utc::now();
        let duration = now - self.updated_at;

        if duration.num_days() > 0 {
            format!("{} days ago", duration.num_days())
        } else if duration.num_hours() > 0 {
            format!("{} hours ago", duration.num_hours())
        } else if duration.num_minutes() > 0 {
            format!("{} minutes ago", duration.num_minutes())
        } else {
            "Just now".to_string()
        }
    }
}
