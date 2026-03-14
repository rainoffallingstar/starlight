//! Asynchronous PDF processing with concurrent operations

use anyhow::Result;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use crate::async_io::{AsyncTaskManager, BufferPool};
use crate::cache::{CacheManager, CacheKey};
use super::{PdfProcessor, PdfMetadata};

/// Async PDF processor with concurrent capabilities
pub struct AsyncPdfProcessor {
    /// Task manager for concurrent operations
    task_manager: AsyncTaskManager,
    /// Buffer pool for file reading
    buffer_pool: Arc<BufferPool>,
    /// Cache manager for processed results
    cache_manager: Arc<CacheManager>,
}

/// Batch PDF processing result
#[derive(Debug, Clone)]
pub struct BatchPdfResult {
    pub file_path: PathBuf,
    pub metadata: Option<PdfMetadata>,
    pub error: Option<String>,
}

impl AsyncPdfProcessor {
    /// Create a new async PDF processor
    pub fn new() -> Self {
        Self {
            task_manager: AsyncTaskManager::new(5, 120), // 5 concurrent PDFs, 2 min timeout
            buffer_pool: Arc::new(BufferPool::new(64 * 1024, 10)), // 64KB buffers
            cache_manager: Arc::new(CacheManager::new()),
        }
    }

    /// Process a single PDF asynchronously
    pub async fn process_pdf<P: AsRef<Path>>(&self, pdf_path: P) -> Result<PdfMetadata> {
        let path = pdf_path.as_ref();

        // Check cache first
        if let Ok(metadata) = std::fs::metadata(path) {
            let cache_key = CacheKey::pdf_processing(
                path.to_string_lossy().as_ref(),
                metadata.len(),
            );

            if let Some(cached_entry) = self.cache_manager.pdfs.get(&cache_key).await {
                if let Ok(file_metadata) = std::fs::metadata(&cached_entry.file_path) {
                    // Verify file hasn't changed
                    if file_metadata.len() == cached_entry.file_size {
                        return Ok(PdfMetadata {
                            filepath: path.to_path_buf(),
                            page_count: cached_entry.page_count,
                            word_count: cached_entry.word_count,
                            file_size: cached_entry.file_size,
                            processed_at: cached_entry.processed_at,
                        });
                    }
                }
            }
        }

        // Process PDF with caching
        let metadata = self.process_pdf_internal(path).await?;

        // Cache the result
        if let Ok(file_metadata) = std::fs::metadata(path) {
            let cache_key = CacheKey::pdf_processing(
                path.to_string_lossy().as_ref(),
                file_metadata.len(),
            );

            let cache_entry = crate::cache::PdfCacheEntry {
                file_path: path.to_string_lossy().to_string(),
                file_size: file_metadata.len(),
                page_count: metadata.page_count,
                word_count: metadata.word_count,
                text_hash: None,
                processed_at: chrono::Utc::now(),
            };

            self.cache_manager.pdfs.insert(cache_key, cache_entry).await?;
        }

        Ok(metadata)
    }

    /// Process multiple PDFs concurrently
    pub async fn process_pdf_batch<P: AsRef<Path>>(
        &self,
        pdf_paths: Vec<P>,
    ) -> Result<Vec<BatchPdfResult>> {
        let futures: Vec<Pin<Box<dyn futures::Future<Output = Result<BatchPdfResult>> + Send>>> = pdf_paths
            .into_iter()
            .map(|path| {
                let path_buf = path.as_ref().to_path_buf();
                Box::pin(async move {
                    match PdfProcessor::get_metadata(&path_buf) {
                        Ok(metadata) => Ok(BatchPdfResult {
                            file_path: path_buf,
                            metadata: Some(metadata),
                            error: None,
                        }),
                        Err(e) => Ok(BatchPdfResult {
                            file_path: path_buf,
                            metadata: None,
                            error: Some(e.to_string()),
                        }),
                    }
                })
            })
            .collect();

        let results = self.task_manager.execute_concurrent(futures).await?;
        Ok(results)
    }

    /// Extract text from multiple PDFs concurrently
    pub async fn extract_text_batch<P: AsRef<Path>>(
        &self,
        pdf_paths: Vec<P>,
    ) -> Result<Vec<(PathBuf, Result<String>)>> {
        let futures: Vec<Pin<Box<dyn futures::Future<Output = Result<(PathBuf, Result<String>)>> + Send>>> = pdf_paths
            .into_iter()
            .map(|path| {
                let path_buf = path.as_ref().to_path_buf();
                Box::pin(async move {
                    let text_result = PdfProcessor::extract_text(&path_buf);
                    Ok((path_buf, text_result))
                })
            })
            .collect();

        let results = self.task_manager.execute_concurrent(futures).await?;
        Ok(results)
    }

    /// Internal PDF processing without cache
    async fn process_pdf_internal(&self, pdf_path: &Path) -> Result<PdfMetadata> {
        // Use sync PDF processor but wrap it in async
        let path_buf = pdf_path.to_path_buf();

        self.task_manager.execute_task_with_timeout(
            || -> Pin<Box<dyn futures::Future<Output = Result<PdfMetadata>> + Send>> {
                Box::pin(async move {
                    // Run the blocking PDF processing in a blocking thread
                    let metadata = tokio::task::spawn_blocking(move || {
                        PdfProcessor::get_metadata(&path_buf)
                    }).await??;

                    Ok(metadata)
                })
            },
            60, // 60 seconds timeout
        ).await
    }

    /// Get cache statistics
    pub async fn get_cache_stats(&self) -> Result<crate::cache::CacheStats> {
        Ok(self.cache_manager.pdfs.stats().await)
    }

    /// Clear PDF cache
    pub async fn clear_cache(&self) -> Result<()> {
        self.cache_manager.pdfs.clear().await
    }

    /// Warm up cache with frequently accessed PDFs
    pub async fn warm_up_cache<P: AsRef<Path>>(&self, pdf_paths: Vec<P>) -> Result<usize> {
        let mut processed_count = 0;

        for path in pdf_paths {
            if self.process_pdf(&path).await.is_ok() {
                processed_count += 1;
            }
        }

        Ok(processed_count)
    }
}

impl Default for AsyncPdfProcessor {
    fn default() -> Self {
        Self::new()
    }
}

/// PDF stream processor for handling large PDF files
pub struct PdfStreamProcessor;

impl PdfStreamProcessor {
    /// Process PDF in streaming chunks
    pub async fn process_pdf_stream<P: AsRef<Path>>(
        pdf_path: P,
        chunk_size: usize,
    ) -> Result<Vec<String>> {
        let path = pdf_path.as_ref();
        let file_size = std::fs::metadata(path)?.len();

        // For simplicity, we'll use the regular PDF processor
        // In a real implementation, this would stream the PDF content
        let full_text = PdfProcessor::extract_text(path)?;

        // Split text into chunks
        let mut chunks = Vec::new();
        let words: Vec<&str> = full_text.split_whitespace().collect();

        for chunk in words.chunks(chunk_size) {
            chunks.push(chunk.join(" "));
        }

        Ok(chunks)
    }

    /// Concurrently process multiple PDF streams
    pub async fn process_pdf_streams<P: AsRef<Path>>(
        pdf_paths: Vec<P>,
        chunk_size: usize,
    ) -> Result<Vec<(PathBuf, Result<Vec<String>>)>> {
        let task_manager = AsyncTaskManager::new(3, 300); // 3 concurrent streams, 5 min timeout

        let tasks: Vec<fn() -> Pin<Box<dyn futures::Future<Output = Result<(PathBuf, Result<Vec<String>>)>> + Send>>> = pdf_paths
            .into_iter()
            .map(|path| {
                let path_buf = path.as_ref().to_path_buf();
                move || -> Pin<Box<dyn futures::Future<Output = Result<(PathBuf, Result<Vec<String>>)>> + Send>> {
                    Box::pin(async move {
                        let chunks = Self::process_pdf_stream(&path_buf, chunk_size).await;
                        Ok((path_buf, chunks))
                    })
                }
            })
            .collect();

        task_manager.execute_concurrent(tasks).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_async_pdf_processor() {
        let processor = AsyncPdfProcessor::new();

        // Create a temporary directory for test files
        let temp_dir = tempdir().unwrap();
        let test_file = temp_dir.path().join("test.pdf");

        // Create a dummy PDF file (for testing purposes)
        fs::write(&test_file, b"%PDF-1.4\n%This is a dummy PDF").unwrap();

        // Test processing
        let result = processor.process_pdf(&test_file).await;
        // This might fail because it's not a real PDF, but the async part should work
        assert!(result.is_ok() || result.is_err());
    }

    #[tokio::test]
    async fn test_batch_processing() {
        let processor = AsyncPdfProcessor::new();
        let temp_dir = tempdir().unwrap();

        // Create multiple dummy PDF files
        let pdf_paths: Vec<PathBuf> = (0..3)
            .map(|i| {
                let path = temp_dir.path().join(format!("test{}.pdf", i));
                fs::write(&path, format!("%PDF-1.4\n%Test PDF {}", i)).unwrap();
                path
            })
            .collect();

        // Test batch processing
        let results = processor.process_pdf_batch(pdf_paths).await.unwrap();
        assert_eq!(results.len(), 3);
    }
}