//! SQLite-based session management for Starlight CLI

use crate::config::{ChatMessage, ProviderOverride, ModelInfo};
use crate::storage::{Storage, StorageConfig, SessionData, MessageData, PdfData};
use crate::cache::{CacheManager, CacheKey};
use anyhow::{Result, Context};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;
use lru::LruCache;

/// PDF information for RAG
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfInfo {
    /// File name
    pub filename: String,
    /// File path
    pub filepath: PathBuf,
    /// File size in bytes
    pub size: u64,
    /// Page count
    pub page_count: Option<u32>,
    /// Word count
    pub word_count: Option<usize>,
    /// Added timestamp
    pub added_at: DateTime<Utc>,
    /// Embedding status
    pub embedded: bool,
}

/// Memory slot for long-term storage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemorySlot {
    /// Slot identifier
    pub slot: String,
    /// Memory content
    pub content: String,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last updated timestamp
    pub updated_at: DateTime<Utc>,
}

/// Session data structure
#[derive(Debug, Clone)]
pub struct Session {
    /// Unique session identifier
    pub id: String,
    /// Session title (auto-generated)
    pub title: String,
    /// Messages in this session (lazy loaded)
    pub messages: Vec<ChatMessage>,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
    /// Provider used for this session
    pub provider: String,
    /// Model used for this session
    pub model: String,
    /// Session metadata
    pub metadata: HashMap<String, serde_json::Value>,
    /// Loaded PDFs for RAG
    pub pdfs: Vec<PdfInfo>,
    /// Image directory for generated images
    pub image_directory: Option<PathBuf>,
    /// Last displayed image info
    pub last_image: Option<ImageInfo>,
    /// Memory slots
    pub memory_slots: HashMap<String, MemorySlot>,
    /// System prompt for this session
    pub system_prompt: Option<String>,
    /// Provider override for this session
    pub provider_override: Option<ProviderOverride>,
    /// Cached model information
    pub cached_models: Option<Vec<ModelInfo>>,
    /// Whether messages have been loaded from storage
    pub messages_loaded: bool,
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

/// SQLite-based session manager with LRU cache
pub struct SessionManager {
    /// Storage backend
    storage: Arc<dyn Storage>,
    /// In-memory cache for active sessions
    cache: Arc<RwLock<LruCache<String, Session>>>,
    /// Cache manager for frequently accessed data
    cache_manager: Arc<CacheManager>,
    /// Sessions directory path (for backward compatibility)
    sessions_dir: PathBuf,
    /// Current active session ID
    current_session_id: Arc<RwLock<Option<String>>>,
}

impl SessionManager {
    /// Create a new session manager with SQLite storage
    pub async fn new<P: AsRef<Path>>(sessions_dir: P) -> Result<Self> {
        let sessions_dir = sessions_dir.as_ref().to_path_buf();

        // Create storage configuration
        let storage_config = StorageConfig {
            db_path: sessions_dir.join("starlight.db").to_string_lossy().to_string(),
            cache_size: 10,
            enable_wal: true,
        };

        // Create storage backend
        let storage = crate::storage::create_storage(storage_config).await?;

        // Initialize storage
        storage.initialize().await?;

        // Create LRU cache
        let cache = LruCache::new(std::num::NonZeroUsize::new(10)
            .expect("Failed to create LRU cache"));

        Ok(Self {
            storage: Arc::new(storage),
            cache: Arc::new(RwLock::new(cache)),
            cache_manager: Arc::new(CacheManager::new()),
            sessions_dir,
            current_session_id: Arc::new(RwLock::new(None)),
        })
    }

    /// Create a new session
    pub async fn new_session(&mut self, provider: String, model: String) -> Result<String> {
        let now = Utc::now();
        let session_id = Uuid::new_v4().to_string();

        // Create session data
        let session_data = SessionData {
            id: session_id,
            title: "New Session".to_string(),
            provider,
            model,
            system_prompt: None,
            created_at: now,
            updated_at: now,
            metadata: HashMap::new(),
        };

        // Save to storage
        self.storage.create_session(&session_data).await?;

        // Create session object for cache
        let session = Session {
            id: session_id,
            title: "New Session".to_string(),
            messages: Vec::new(),
            created_at: now,
            updated_at: now,
            provider,
            model,
            metadata: HashMap::new(),
            pdfs: Vec::new(),
            image_directory: Some(self.sessions_dir.join("image_gen").join(&session_id)),
            last_image: None,
            memory_slots: HashMap::new(),
            system_prompt: None,
            provider_override: None,
            cached_models: None,
            messages_loaded: true,
        };

        // Add to cache
        {
            let mut cache = self.cache.write().await;
            cache.put(session_id.clone(), session);
        }

        // Set as current session
        {
            let mut current_id = self.current_session_id.write().await;
            *current_id = Some(session_id.clone());
        }

        Ok(session_id)
    }

    /// Get current session
    pub async fn current_session(&self) -> Option<Session> {
        let current_id = self.current_session_id.read().await;
        if let Some(id) = current_id.as_ref() {
            self.get_session(id).await.ok()
        } else {
            None
        }
    }

    /// Get current session as mutable
    pub async fn current_session_mut(&mut self) -> Option<&mut Session> {
        // This is a bit tricky with the Arc<RwLock> pattern
        // For now, we'll use a simpler approach
        let current_id = self.current_session_id.read().await;
        if let Some(id) = current_id.as_ref() {
            // Try to get from cache first
            {
                let mut cache = self.cache.write().await;
                if let Some(session) = cache.get_mut(id) {
                    return Some(session);
                }
            }

            // If not in cache, load from storage
            if let Ok(session_data) = self.storage.get_session(id).await {
                if let Some(data) = session_data {
                    let session = self.session_data_to_session(&data).await;

                    // Add to cache
                    {
                        let mut cache = self.cache.write().await;
                        cache.put(id.clone(), session.clone());
                    }

                    // Return mutable reference from cache
                    {
                        let mut cache = self.cache.write().await;
                        cache.get_mut(id)
                    }
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        }
    }

    /// Get session by ID
    pub async fn get_session(&self, session_id: &str) -> Result<Option<Session>> {
        // Check session cache first
        {
            let cache = self.cache.read().await;
            if let Some(session) = cache.get(session_id) {
                return Ok(Some(session.clone()));
            }
        }

        // Check persistent cache
        let cache_key = CacheKey::session(session_id);
        if let Some(cached_session) = self.cache_manager.sessions.get(&cache_key).await {
            let session = self.session_data_to_session(&cached_session).await;

            // Add to in-memory cache
            {
                let mut cache = self.cache.write().await;
                cache.put(session_id.to_string(), session.clone());
            }

            return Ok(Some(session));
        }

        // Load from storage
        if let Some(session_data) = self.storage.get_session(session_id).await? {
            let session = self.session_data_to_session(&session_data).await;

            // Add to in-memory cache
            {
                let mut cache = self.cache.write().await;
                cache.put(session_id.to_string(), session.clone());
            }

            // Add to persistent cache
            let cache_key = CacheKey::session(session_id);
            self.cache_manager.sessions.insert(cache_key, session_data).await?;

            Ok(Some(session))
        } else {
            Ok(None)
        }
    }

    /// Convert SessionData to Session (with lazy loading)
    async fn session_data_to_session(&self, data: &SessionData) -> Session {
        // Load PDFs
        let pdfs = if let Ok(pdf_data_list) = self.storage.get_pdfs(&data.id).await {
            pdf_data_list.into_iter().map(|pdf_data| {
                PdfInfo {
                    filename: pdf_data.filename,
                    filepath: PathBuf::from(pdf_data.filepath),
                    size: pdf_data.size,
                    page_count: pdf_data.page_count,
                    word_count: pdf_data.word_count.map(|w| w as usize),
                    added_at: pdf_data.created_at,
                    embedded: pdf_data.embedding_model.is_some(),
                }
            }).collect()
        } else {
            Vec::new()
        };

        // Load memory slots (0-9)
        let mut memory_slots = HashMap::new();
        for slot in 0..10 {
            if let Ok(Some(content)) = self.storage.get_memory_slot(&data.id, slot).await {
                let now = Utc::now();
                let memory_slot = MemorySlot {
                    slot: format!("slot_{}", slot),
                    content,
                    created_at: now,
                    updated_at: now,
                };
                memory_slots.insert(memory_slot.slot.clone(), memory_slot);
            }
        }

        Session {
            id: data.id.clone(),
            title: data.title.clone(),
            messages: Vec::new(), // Lazy loaded
            created_at: data.created_at,
            updated_at: data.updated_at,
            provider: data.provider.clone(),
            model: data.model.clone(),
            metadata: data.metadata.as_object()
                .map(|obj| obj.iter()
                    .filter_map(|(k, v)| {
                        if let Ok(value) = serde_json::from_value(v.clone()) {
                            Some((k.clone(), value))
                        } else {
                            None
                        }
                    })
                    .collect())
                .unwrap_or_default(),
            pdfs,
            image_directory: Some(self.sessions_dir.join("image_gen").join(&data.id)),
            last_image: None,
            memory_slots,
            system_prompt: data.system_prompt.clone(),
            provider_override: None,
            cached_models: None,
            messages_loaded: false,
        }
    }

    /// Save current session to storage
    pub async fn save_current_session(&self) -> Result<()> {
        let current_id = self.current_session_id.read().await;
        if let Some(id) = current_id.as_ref() {
            // Get from cache
            let cache = self.cache.read().await;
            if let Some(session) = cache.get(id) {
                self.save_session(&session).await?;
            }
        }
        Ok(())
    }

    /// Save session to storage
    async fn save_session(&self, session: &Session) -> Result<()> {
        // Convert metadata to JSON Value
        let metadata = serde_json::to_value(session.metadata)?;

        // Create session data
        let session_data = SessionData {
            id: session.id.clone(),
            title: session.title.clone(),
            provider: session.provider.clone(),
            model: session.model.clone(),
            system_prompt: session.system_prompt.clone(),
            created_at: session.created_at,
            updated_at: Utc::now(),
            metadata,
        };

        // Save session data
        self.storage.update_session(&session_data).await?;

        // Save messages if loaded
        if session.messages_loaded {
            for message in &session.messages {
                let message_data = MessageData {
                    id: None,
                    session_id: session.id.clone(),
                    role: message.role.clone(),
                    content: message.content.clone(),
                    timestamp: Utc::now(),
                    metadata: serde_json::Value::Object(serde_json::Map::new()),
                };
                self.storage.add_message(&session.id, &message_data).await?;
            }
        }

        // Save memory slots
        for (slot_name, memory_slot) in &session.memory_slots {
            if let Some(slot_num) = slot_name.strip_prefix("slot_").and_then(|s| s.parse::<u32>().ok()) {
                self.storage.set_memory_slot(&session.id, slot_num, &memory_slot.content).await?;
            }
        }

        Ok(())
    }

    /// Add message to current session
    pub async fn add_message_to_current_session(&mut self, message: ChatMessage) -> Result<()> {
        if let Some(session) = self.current_session_mut().await {
            // Ensure messages are loaded
            if !session.messages_loaded {
                self.load_session_messages(&session.id).await?;
                // Get session again from cache
                if let Some(s) = self.current_session_mut().await {
                    s.messages_loaded = true;
                }
            }

            session.messages.push(message);
            session.updated_at = Utc::now();
            self.save_current_session().await?;
        }
        Ok(())
    }

    /// Load messages for a session
    async fn load_session_messages(&self, session_id: &str) -> Result<()> {
        let messages_data = self.storage.get_messages(session_id, None).await?;
        let messages: Vec<ChatMessage> = messages_data.into_iter().map(|msg_data| {
            ChatMessage {
                role: msg_data.role,
                content: msg_data.content,
            }
        }).collect();

        // Update session in cache with loaded messages
        {
            let mut cache = self.cache.write().await;
            if let Some(session) = cache.get_mut(session_id) {
                session.messages = messages;
                session.messages_loaded = true;
            }
        }

        Ok(())
    }

    /// Set current session by ID
    pub async fn set_current_session(&mut self, session_id: &str) -> Result<()> {
        // Ensure session exists
        if self.get_session(session_id).await?.is_some() {
            let mut current_id = self.current_session_id.write().await;
            *current_id = Some(session_id.to_string());
            Ok(())
        } else {
            Err(anyhow::anyhow!("Session not found: {}", session_id))
        }
    }

    /// List all sessions
    pub async fn list_sessions(&self) -> Result<Vec<SessionInfo>> {
        let session_infos = self.storage.list_sessions(None).await?;

        let mut sessions = Vec::new();
        for info in session_infos {
            sessions.push(SessionInfo {
                id: info.id,
                title: info.title,
                provider: info.provider,
                model: info.model,
                message_count: info.message_count,
                pdf_count: info.pdf_count,
                created_at: info.created_at,
                updated_at: info.updated_at,
            });
        }

        Ok(sessions)
    }

    /// Delete session
    pub async fn delete_session(&mut self, session_id: &str) -> Result<()> {
        self.storage.delete_session(session_id).await?;

        // Remove from cache
        {
            let mut cache = self.cache.write().await;
            cache.pop(session_id);
        }

        // Clear current session if it was the deleted one
        {
            let mut current_id = self.current_session_id.write().await;
            if current_id.as_ref() == Some(&session_id.to_string()) {
                *current_id = None;
            }
        }

        Ok(())
    }

    /// Add PDF to current session
    pub async fn add_pdf_to_current_session(&mut self, pdf_info: PdfInfo) -> Result<()> {
        if let Some(session) = self.current_session_mut().await {
            // Add to session
            session.pdfs.push(pdf_info.clone());

            // Save to storage
            let pdf_data = PdfData {
                id: Uuid::new_v4().to_string(),
                session_id: session.id.clone(),
                filename: pdf_info.filename,
                filepath: pdf_info.filepath.to_string_lossy().to_string(),
                size: pdf_info.size,
                page_count: pdf_info.page_count,
                word_count: pdf_info.word_count.map(|w| w as u32),
                chunk_count: None,
                embedding_model: None,
                created_at: pdf_info.added_at,
                metadata: serde_json::Value::Object(serde_json::Map::new()),
            };
            self.storage.add_pdf(&session.id, &pdf_data).await?;

            self.save_current_session().await?;
        }
        Ok(())
    }

    /// Remove PDF from current session
    pub async fn remove_pdf_from_current_session(&mut self, filename: &str) -> Result<()> {
        if let Some(session) = self.current_session_mut().await {
            // Remove from session
            session.pdfs.retain(|pdf| pdf.filename != filename);

            // Find PDF ID and remove from storage
            if let Ok(pdfs) = self.storage.get_pdfs(&session.id).await {
                for pdf in pdfs {
                    if pdf.filename == filename {
                        self.storage.remove_pdf(&session.id, &pdf.id).await?;
                        break;
                    }
                }
            }

            self.save_current_session().await?;
        }
        Ok(())
    }

    /// Save sessions directory (for backward compatibility)
    pub fn sessions_dir(&self) -> &Path {
        &self.sessions_dir
    }

    /// Close the session manager
    pub async fn close(&self) -> Result<()> {
        self.storage.close().await?;
        Ok(())
    }

    /// Get cache statistics
    pub async fn get_cache_stats(&self) -> std::collections::HashMap<String, crate::cache::CacheStats> {
        self.cache_manager.get_all_stats().await
    }

    /// Clear all caches
    pub async fn clear_caches(&self) -> Result<()> {
        self.cache_manager.clear_all().await?;

        // Clear LRU cache
        let mut cache = self.cache.write().await;
        cache.clear();

        Ok(())
    }
}

/// Session information for listing
#[derive(Debug, Clone)]
pub struct SessionInfo {
    pub id: String,
    pub title: String,
    pub provider: String,
    pub model: String,
    pub message_count: usize,
    pub pdf_count: usize,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}