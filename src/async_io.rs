//! Asynchronous I/O optimizations for Starlight CLI

use anyhow::Result;
use futures::future::join_all;
use std::pin::Pin;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{timeout, Duration as TokioDuration};

type BoxedResultFuture<T> = Pin<Box<dyn futures::Future<Output = Result<T>> + Send>>;

/// Async task manager for concurrent operations
#[derive(Debug)]
pub struct AsyncTaskManager {
    /// Maximum number of concurrent tasks
    max_concurrent: usize,
    /// Default timeout for tasks
    default_timeout: TokioDuration,
}

impl AsyncTaskManager {
    /// Create a new async task manager
    pub fn new(max_concurrent: usize, default_timeout_secs: u64) -> Self {
        Self {
            max_concurrent,
            default_timeout: TokioDuration::from_secs(default_timeout_secs),
        }
    }

    /// Execute a single task with timeout
    pub async fn execute_task<T, Fut>(&self, future: Fut) -> Result<T>
    where
        Fut: futures::Future<Output = Result<T>> + Send + 'static,
    {
        timeout(self.default_timeout, future)
            .await
            .map_err(|_| anyhow::anyhow!("Task timed out after {:?}", self.default_timeout))?
    }

    /// Execute multiple tasks concurrently with a limit
    pub async fn execute_concurrent<T>(&self, futures: Vec<BoxedResultFuture<T>>) -> Result<Vec<T>>
    where
        T: Send + 'static,
    {
        // Use concurrency limit with semaphore
        let semaphore = Arc::new(tokio::sync::Semaphore::new(self.max_concurrent));

        let limited_futures: Vec<BoxedResultFuture<T>> = futures
            .into_iter()
            .map(|future| {
                let semaphore = semaphore.clone();
                Box::pin(async move {
                    let _permit = semaphore
                        .acquire()
                        .await
                        .map_err(|e| anyhow::anyhow!("Semaphore error: {}", e))?;
                    future.await
                }) as BoxedResultFuture<T>
            })
            .collect();

        let results = join_all(limited_futures).await;
        results.into_iter().collect()
    }

    /// Execute tasks with custom timeout
    pub async fn execute_with_timeout<T, Fut>(&self, future: Fut, timeout_secs: u64) -> Result<T>
    where
        Fut: futures::Future<Output = Result<T>> + Send + 'static,
    {
        timeout(TokioDuration::from_secs(timeout_secs), future)
            .await
            .map_err(|_| anyhow::anyhow!("Task timed out after {} seconds", timeout_secs))?
    }

    /// Get current concurrency limit
    pub fn max_concurrent(&self) -> usize {
        self.max_concurrent
    }
}

/// Statistics for async operations
#[derive(Debug, Clone)]
pub struct AsyncStats {
    pub max_concurrent: usize,
    pub current_tasks: usize,
}

/// Buffer pool for reusing buffers
pub struct BufferPool {
    buffers: Arc<RwLock<Vec<Vec<u8>>>>,
    buffer_size: usize,
}

impl BufferPool {
    /// Create a new buffer pool
    pub fn new(buffer_size: usize, initial_count: usize) -> Self {
        let buffers = (0..initial_count).map(|_| vec![0u8; buffer_size]).collect();

        Self {
            buffers: Arc::new(RwLock::new(buffers)),
            buffer_size,
        }
    }

    /// Get a buffer from the pool
    pub async fn get_buffer(&self) -> Vec<u8> {
        let mut buffers = self.buffers.write().await;

        if let Some(buffer) = buffers.pop() {
            buffer
        } else {
            vec![0u8; self.buffer_size]
        }
    }

    /// Return a buffer to the pool
    pub async fn return_buffer(&self, buffer: Vec<u8>) {
        if buffer.len() == self.buffer_size {
            let mut buffers = self.buffers.write().await;
            if buffers.len() < 100 {
                // Limit pool size to prevent memory leaks
                buffers.push(buffer);
            }
        }
    }
}

/// Concurrent file reader for multiple files
pub struct ConcurrentFileReader;

impl ConcurrentFileReader {
    /// Read multiple files concurrently
    pub async fn read_files(file_paths: Vec<String>) -> Result<Vec<(String, String)>> {
        let futures: Vec<BoxedResultFuture<(String, String)>> = file_paths
            .into_iter()
            .map(|path| {
                let path_buf = path.clone();
                Box::pin(async move {
                    let content = tokio::fs::read_to_string(&path_buf)
                        .await
                        .map_err(|e| anyhow::anyhow!("Failed to read file {}: {}", path_buf, e))?;
                    Ok((path_buf, content))
                }) as BoxedResultFuture<(String, String)>
            })
            .collect();

        let results = join_all(futures).await;
        results.into_iter().collect()
    }

    /// Write multiple files concurrently
    pub async fn write_files(file_data: Vec<(String, String)>) -> Result<()> {
        let futures: Vec<BoxedResultFuture<()>> = file_data
            .into_iter()
            .map(|(path, content)| {
                Box::pin(async move {
                    // Ensure parent directory exists
                    if let Some(parent) = std::path::Path::new(&path).parent() {
                        tokio::fs::create_dir_all(parent).await.map_err(|e| {
                            anyhow::anyhow!("Failed to create directory for {}: {}", path, e)
                        })?;
                    }

                    tokio::fs::write(&path, content)
                        .await
                        .map_err(|e| anyhow::anyhow!("Failed to write file {}: {}", path, e))?;
                    Ok(())
                }) as BoxedResultFuture<()>
            })
            .collect();

        let results = join_all(futures).await;
        for result in results {
            result?;
        }
        Ok(())
    }
}

impl Default for BufferPool {
    fn default() -> Self {
        Self::new(64 * 1024, 10)
    }
}

impl Default for AsyncTaskManager {
    fn default() -> Self {
        Self::new(10, 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_async_task_manager() {
        let manager = AsyncTaskManager::new(2, 5);

        let future = async {
            tokio::time::sleep(TokioDuration::from_millis(100)).await;
            Ok("test".to_string())
        };

        let result = manager.execute_task(future).await.unwrap();
        assert_eq!(result, "test");
    }

    #[tokio::test]
    async fn test_concurrent_file_operations() {
        let test_files = vec!["test1.txt".to_string(), "test2.txt".to_string()];

        // Create test files
        for (i, file) in test_files.iter().enumerate() {
            tokio::fs::write(file, format!("content {}", i))
                .await
                .unwrap();
        }

        // Read files concurrently
        let results = ConcurrentFileReader::read_files(test_files).await.unwrap();
        assert_eq!(results.len(), 2);

        // Cleanup
        tokio::fs::remove_file("test1.txt").await.ok();
        tokio::fs::remove_file("test2.txt").await.ok();
    }

    #[tokio::test]
    async fn test_buffer_pool() {
        let pool = BufferPool::new(1024, 5);

        let buffer = pool.get_buffer().await;
        assert_eq!(buffer.len(), 1024);

        pool.return_buffer(buffer).await;

        // Should reuse the buffer
        let buffer2 = pool.get_buffer().await;
        assert_eq!(buffer2.len(), 1024);
    }
}
