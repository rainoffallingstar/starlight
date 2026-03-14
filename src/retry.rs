//! Retry logic with exponential backoff for network operations

use crate::error::{Result, StarlightError};
use std::time::Duration;

/// Retry configuration
#[derive(Debug, Clone)]
pub struct RetryConfig {
    /// Maximum number of retry attempts
    pub max_attempts: u32,
    /// Initial delay before first retry
    pub initial_delay: Duration,
    /// Multiplier for exponential backoff
    pub backoff_multiplier: f64,
    /// Maximum delay between attempts
    pub max_delay: Duration,
    /// Whether to retry on rate limit errors
    pub retry_on_rate_limit: bool,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            initial_delay: Duration::from_millis(1000),
            backoff_multiplier: 2.0,
            max_delay: Duration::from_secs(30),
            retry_on_rate_limit: true,
        }
    }
}

/// Retry configuration for quick operations (like model listing)
pub fn quick_retry() -> RetryConfig {
    RetryConfig {
        max_attempts: 2,
        initial_delay: Duration::from_millis(500),
        backoff_multiplier: 1.5,
        max_delay: Duration::from_secs(5),
        retry_on_rate_limit: true,
    }
}

/// Retry configuration for long operations (like chat completion)
pub fn slow_retry() -> RetryConfig {
    RetryConfig {
        max_attempts: 3,
        initial_delay: Duration::from_secs(2),
        backoff_multiplier: 2.0,
        max_delay: Duration::from_secs(60),
        retry_on_rate_limit: true,
    }
}

/// Execute an operation with retry logic
pub async fn retry_with_config<F, Fut, T>(config: &RetryConfig, mut operation: F) -> Result<T>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<T>>,
{
    let mut delay = config.initial_delay;

    for attempt in 1..=config.max_attempts {
        match operation().await {
            Ok(result) => return Ok(result),
            Err(e) => {
                // Check if we should retry
                if attempt == config.max_attempts {
                    return Err(e);
                }

                if !should_retry(&e, config.retry_on_rate_limit) {
                    return Err(e);
                }

                // Show retry message on first attempt
                if attempt == 1 {
                    eprintln!(
                        "\n⚠ Request failed, retrying in {:?} (attempt {}/{})",
                        delay, attempt, config.max_attempts
                    );
                }

                // Wait before retrying
                tokio::time::sleep(delay).await;

                // Exponential backoff
                delay = std::cmp::min(
                    Duration::from_millis(
                        (delay.as_millis() as f64 * config.backoff_multiplier) as u64,
                    ),
                    config.max_delay,
                );
            }
        }
    }

    Err(StarlightError::InternalError(
        "All retry attempts failed".to_string(),
    ))
}

/// Determine if an error is retryable
fn should_retry(error: &StarlightError, retry_on_rate_limit: bool) -> bool {
    match error {
        // Network-related errors are always retryable
        StarlightError::ApiError(e) => {
            // Check error message for indicators of recoverable issues
            let error_str = e.to_lowercase();
            error_str.contains("timeout")
                || error_str.contains("connection")
                || error_str.contains("network")
                || error_str.contains("500")
                || error_str.contains("502")
                || error_str.contains("503")
                || error_str.contains("504")
                || (retry_on_rate_limit && error_str.contains("429"))
        }
        StarlightError::Timeout(_) => true,
        StarlightError::RateLimitExceeded(_) => retry_on_rate_limit,
        StarlightError::ServerError(_) => true,
        // Don't retry on authentication or configuration errors
        StarlightError::AuthenticationFailed(_) => false,
        StarlightError::ConfigError(_) => false,
        StarlightError::InvalidProvider(_) => false,
        StarlightError::InvalidModel(_) => false,
        // Storage errors might be transient
        StarlightError::StorageError(e) => {
            // Some SQLite errors might be transient (locked database)
            e.to_string().contains("database is locked") || e.to_string().contains("busy")
        }
        // Don't retry on other errors
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::StarlightError;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[tokio::test]
    async fn test_retry_success_on_second_attempt() {
        let counter = AtomicU32::new(0);
        let result = retry_with_config(&RetryConfig::default(), || async {
            let count = counter.fetch_add(1, Ordering::SeqCst);
            if count == 0 {
                Err(StarlightError::Timeout(30))
            } else {
                Ok("success")
            }
        })
        .await;

        assert_eq!(result.unwrap(), "success");
        assert_eq!(counter.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn test_retry_max_attempts() {
        let counter = AtomicU32::new(0);
        let result: Result<String> = retry_with_config(
            &RetryConfig {
                max_attempts: 3,
                ..Default::default()
            },
            || async {
                counter.fetch_add(1, Ordering::SeqCst);
                Err(StarlightError::Timeout(30))
            },
        )
        .await;

        assert!(result.is_err());
        assert_eq!(counter.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn test_no_retry_on_auth_error() {
        let counter = AtomicU32::new(0);
        let result: Result<String> = retry_with_config(&RetryConfig::default(), || async {
            counter.fetch_add(1, Ordering::SeqCst);
            Err(StarlightError::AuthenticationFailed("bad key".to_string()))
        })
        .await;

        assert!(result.is_err());
        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }
}
