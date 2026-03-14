use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Cache entry with expiration
#[derive(Debug, Clone)]
pub struct CacheEntry<T> {
    pub value: T,
    pub created_at: Instant,
    pub ttl: Duration,
}

impl<T> CacheEntry<T> {
    pub fn new(value: T, ttl: Duration) -> Self {
        Self {
            value,
            created_at: Instant::now(),
            ttl,
        }
    }

    pub fn is_expired(&self) -> bool {
        self.created_at.elapsed() > self.ttl
    }

    pub fn is_fresh(&self, freshness_threshold: Duration) -> bool {
        self.created_at.elapsed() < freshness_threshold
    }
}

/// Generic cache service
pub struct CacheService<T: Clone> {
    entries: HashMap<String, CacheEntry<T>>,
    default_ttl: Duration,
}

impl<T: Clone> CacheService<T> {
    pub fn new(default_ttl: Duration) -> Self {
        Self {
            entries: HashMap::new(),
            default_ttl,
        }
    }

    /// Insert a value into the cache with default TTL
    pub fn insert(&mut self, key: String, value: T) {
        let entry = CacheEntry::new(value, self.default_ttl);
        self.entries.insert(key, entry);
    }

    /// Insert a value with custom TTL
    pub fn insert_with_ttl(&mut self, key: String, value: T, ttl: Duration) {
        let entry = CacheEntry::new(value, ttl);
        self.entries.insert(key, entry);
    }

    /// Get a value from the cache if it exists and is not expired
    pub fn get(&self, key: &str) -> Option<&T> {
        self.entries.get(key).and_then(|entry| {
            if entry.is_expired() {
                None
            } else {
                Some(&entry.value)
            }
        })
    }

    /// Get a value if it's fresh within the threshold
    pub fn get_fresh(&self, key: &str, freshness_threshold: Duration) -> Option<&T> {
        self.entries.get(key).and_then(|entry| {
            if entry.is_fresh(freshness_threshold) {
                Some(&entry.value)
            } else {
                None
            }
        })
    }

    /// Remove expired entries
    pub fn cleanup_expired(&mut self) {
        self.entries.retain(|_, entry| !entry.is_expired());
    }

    /// Clear all entries
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Get the number of entries in the cache
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if the cache is empty
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Get all keys in the cache
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.entries.keys()
    }
}

impl<T: Clone> Default for CacheService<T>
where
    T: Default,
{
    fn default() -> Self {
        Self::new(Duration::from_secs(3600)) // 1 hour default TTL
    }
}
