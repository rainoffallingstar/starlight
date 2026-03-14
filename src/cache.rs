//! Caching module for frequently accessed data

use anyhow::Result;
use chrono::{DateTime, Duration as ChronoDuration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Cache entry with expiration
#[derive(Debug, Clone)]
pub struct CacheEntry<T> {
    /// The cached value
    pub value: T,
    /// When the entry was created
    pub created_at: DateTime<Utc>,
    /// When the entry expires
    pub expires_at: DateTime<Utc>,
    /// Number of times this entry has been accessed
    pub access_count: u64,
}

impl<T> CacheEntry<T> {
    /// Create a new cache entry
    pub fn new(value: T, ttl_seconds: u64) -> Self {
        let now = Utc::now();
        Self {
            value,
            created_at: now,
            expires_at: now + ChronoDuration::seconds(ttl_seconds as i64),
            access_count: 0,
        }
    }

    /// Check if the entry is expired
    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }

    /// Mark the entry as accessed
    pub fn accessed(&mut self) {
        self.access_count += 1;
    }

    /// Get the value if not expired
    pub fn get(&mut self) -> Option<&T> {
        if self.is_expired() {
            None
        } else {
            self.accessed();
            Some(&self.value)
        }
    }
}

/// Generic LRU cache with TTL
#[derive(Debug)]
pub struct TimedCache<K, V>
where
    K: Hash + Eq + Clone + Send + Sync + 'static,
    V: Clone + Send + Sync + 'static,
{
    /// Internal storage for cache entries
    entries: Arc<RwLock<HashMap<K, CacheEntry<V>>>>,
    /// Maximum number of entries
    max_entries: usize,
    /// Default TTL in seconds
    default_ttl: u64,
    /// Cleanup interval in seconds
    cleanup_interval: u64,
}

impl<K, V> TimedCache<K, V>
where
    K: Hash + Eq + Clone + Send + Sync + 'static,
    V: Clone + Send + Sync + 'static,
{
    /// Create a new timed cache
    pub fn new(max_entries: usize, default_ttl: u64, cleanup_interval: u64) -> Self {
        let cache = Self {
            entries: Arc::new(RwLock::new(HashMap::new())),
            max_entries,
            default_ttl,
            cleanup_interval,
        };

        // Start cleanup task
        cache.start_cleanup_task();
        cache
    }

    /// Insert a value into the cache
    pub async fn insert(&self, key: K, value: V) -> Result<()> {
        let mut entries = self.entries.write().await;

        // Remove expired entries if cache is full
        if entries.len() >= self.max_entries {
            self.remove_expired_locked(&mut entries).await;

            // If still full, remove the least recently used entries
            if entries.len() >= self.max_entries {
                self.evict_lru_locked(&mut entries, self.max_entries / 4)
                    .await;
            }
        }

        let entry = CacheEntry::new(value, self.default_ttl);
        entries.insert(key, entry);
        Ok(())
    }

    /// Insert with custom TTL
    pub async fn insert_with_ttl(&self, key: K, value: V, ttl_seconds: u64) -> Result<()> {
        let mut entries = self.entries.write().await;

        // Remove expired entries if cache is full
        if entries.len() >= self.max_entries {
            self.remove_expired_locked(&mut entries).await;
        }

        let entry = CacheEntry::new(value, ttl_seconds);
        entries.insert(key, entry);
        Ok(())
    }

    /// Get a value from the cache
    pub async fn get(&self, key: &K) -> Option<V> {
        let mut entries = self.entries.write().await;

        if let Some(entry) = entries.get_mut(key) {
            if entry.is_expired() {
                entries.remove(key);
                None
            } else {
                entry.accessed();
                Some(entry.value.clone())
            }
        } else {
            None
        }
    }

    /// Check if a key exists (and is not expired)
    pub async fn contains(&self, key: &K) -> bool {
        let mut entries = self.entries.write().await;

        if let Some(entry) = entries.get_mut(key) {
            if entry.is_expired() {
                entries.remove(key);
                false
            } else {
                true
            }
        } else {
            false
        }
    }

    /// Remove a specific key
    pub async fn remove(&self, key: &K) -> Option<V> {
        let mut entries = self.entries.write().await;
        entries.remove(key).map(|e| e.value)
    }

    /// Clear all entries
    pub async fn clear(&self) -> Result<()> {
        let mut entries = self.entries.write().await;
        entries.clear();
        Ok(())
    }

    /// Get cache statistics
    pub async fn stats(&self) -> CacheStats {
        let entries = self.entries.read().await;

        let mut expired_count = 0;
        let mut total_accesses = 0;
        let total_entries = entries.len();

        for entry in entries.values() {
            if entry.is_expired() {
                expired_count += 1;
            }
            total_accesses += entry.access_count;
        }

        CacheStats {
            total_entries,
            expired_entries: expired_count,
            total_accesses,
            max_entries: self.max_entries,
        }
    }

    /// Remove expired entries
    async fn remove_expired_locked(&self, entries: &mut HashMap<K, CacheEntry<V>>) {
        let now = Utc::now();
        entries.retain(|_, entry| entry.expires_at > now);
    }

    /// Evict least recently used entries
    async fn evict_lru_locked(&self, entries: &mut HashMap<K, CacheEntry<V>>, count: usize) {
        // Collect keys with access counts
        let mut items: Vec<(K, u64)> = entries
            .iter()
            .map(|(key, entry)| (key.clone(), entry.access_count))
            .collect();

        // Sort by access count (ascending)
        items.sort_by_key(|(_, access_count)| *access_count);

        // Remove the least accessed entries
        for (key, _) in items.into_iter().take(count) {
            entries.remove(&key);
        }
    }

    /// Start the cleanup task
    fn start_cleanup_task(&self) {
        let entries = self.entries.clone();
        let interval = self.cleanup_interval;

        tokio::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(interval));

            loop {
                interval.tick().await;

                let mut entries = entries.write().await;
                let now = Utc::now();

                // Remove expired entries
                entries.retain(|_, entry| entry.expires_at > now);
            }
        });
    }
}

/// Cache statistics
#[derive(Debug, Clone)]
pub struct CacheStats {
    pub total_entries: usize,
    pub expired_entries: usize,
    pub total_accesses: u64,
    pub max_entries: usize,
}

/// Model information cache
pub type ModelCache = TimedCache<String, crate::config::ModelInfo>;

/// Session metadata cache
pub type SessionCache = TimedCache<String, crate::storage::SessionData>;

/// PDF processing results cache
pub type PdfProcessingCache = TimedCache<String, PdfCacheEntry>;

/// Embedding cache
pub type EmbeddingCache = TimedCache<String, Vec<f32>>;

/// PDF cache entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfCacheEntry {
    pub file_path: String,
    pub file_size: u64,
    pub page_count: Option<u32>,
    pub word_count: Option<u32>,
    pub text_hash: Option<String>,
    pub processed_at: DateTime<Utc>,
}

/// Cache manager for all cache types
#[derive(Debug)]
pub struct CacheManager {
    /// Model information cache (24h TTL)
    pub models: ModelCache,
    /// Session metadata cache (1h TTL)
    pub sessions: SessionCache,
    /// PDF processing cache (6h TTL)
    pub pdfs: PdfProcessingCache,
    /// Embedding cache (12h TTL)
    pub embeddings: EmbeddingCache,
}

impl CacheManager {
    /// Create a new cache manager
    pub fn new() -> Self {
        Self {
            models: TimedCache::new(100, 86400, 3600), // 100 models, 24h TTL, 1h cleanup
            sessions: TimedCache::new(50, 3600, 600),  // 50 sessions, 1h TTL, 10min cleanup
            pdfs: TimedCache::new(20, 21600, 1800),    // 20 PDFs, 6h TTL, 30min cleanup
            embeddings: TimedCache::new(500, 43200, 3600), // 500 embeddings, 12h TTL, 1h cleanup
        }
    }

    /// Get all cache statistics
    pub async fn get_all_stats(&self) -> HashMap<String, CacheStats> {
        let mut stats = HashMap::new();

        stats.insert("models".to_string(), self.models.stats().await);
        stats.insert("sessions".to_string(), self.sessions.stats().await);
        stats.insert("pdfs".to_string(), self.pdfs.stats().await);
        stats.insert("embeddings".to_string(), self.embeddings.stats().await);

        stats
    }

    /// Clear all caches
    pub async fn clear_all(&self) -> Result<()> {
        self.models.clear().await?;
        self.sessions.clear().await?;
        self.pdfs.clear().await?;
        self.embeddings.clear().await?;
        Ok(())
    }
}

impl Default for CacheManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Cache key generator
pub struct CacheKey;

impl CacheKey {
    /// Generate a cache key for PDF processing
    pub fn pdf_processing(file_path: &str, file_size: u64) -> String {
        format!("pdf:{}:{}:{}", file_path, file_size, Utc::now().timestamp())
    }

    /// Generate a cache key for embeddings
    pub fn embedding(text: &str, model: &str) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        model.hash(&mut hasher);

        format!("embedding:{:016x}:{}", hasher.finish(), model)
    }

    /// Generate a cache key for model info
    pub fn model_info(provider: &str, model: &str) -> String {
        format!("model:{}:{}", provider, model)
    }

    /// Generate a cache key for session
    pub fn session(session_id: &str) -> String {
        format!("session:{}", session_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::{sleep, Duration as TokioDuration};

    #[tokio::test]
    async fn test_cache_basic_operations() {
        let cache: TimedCache<String, String> = TimedCache::new(10, 1, 10);

        // Insert
        cache
            .insert("key1".to_string(), "value1".to_string())
            .await
            .unwrap();

        // Get
        assert_eq!(
            cache.get(&"key1".to_string()).await,
            Some("value1".to_string())
        );

        // Remove
        cache.remove(&"key1".to_string()).await;
        assert_eq!(cache.get(&"key1".to_string()).await, None);
    }

    #[tokio::test]
    async fn test_cache_ttl() {
        let cache: TimedCache<String, String> = TimedCache::new(10, 1, 10);

        // Insert with short TTL
        cache
            .insert_with_ttl("key1".to_string(), "value1".to_string(), 1)
            .await
            .unwrap();

        // Should be available immediately
        assert_eq!(
            cache.get(&"key1".to_string()).await,
            Some("value1".to_string())
        );

        // Wait for expiration
        sleep(TokioDuration::from_secs(2)).await;

        // Should be expired
        assert_eq!(cache.get(&"key1".to_string()).await, None);
    }
}
