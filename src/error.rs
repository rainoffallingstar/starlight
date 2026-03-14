//! Error handling for Starlight CLI

use thiserror::Error;

/// Main error type for Starlight CLI
#[derive(Error, Debug)]
pub enum StarlightError {
    #[error("API request failed: {0}")]
    ApiError(String),

    /// Create ApiError from reqwest::Error
    #[error("API request failed: {0}")]
    #[from(reqwest::Error)]
    RequestError(reqwest::Error),

    #[error("JSON serialization/deserialization error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("YAML parsing error: {0}")]
    YamlError(#[from] serde_yaml::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Session not found: {0}")]
    SessionNotFound(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Storage error: {0}")]
    StorageError(#[from] sqlx::Error),

    #[error("UTF-8 encoding error: {0}")]
    Utf8Error(#[from] std::str::Utf8Error),

    #[error("Base64 decoding error: {0}")]
    Base64Error(#[from] base64::DecodeError),

    #[error("UUID parsing error: {0}")]
    UuidError(#[from] uuid::Error),

    #[error("Chrono parsing error: {0}")]
    ChronoError(#[from] chrono::ParseError),

    #[error("Image processing error: {0}")]
    ImageError(String),

    #[error("PDF processing error: {0}")]
    PdfError(String),

    #[error("Embedding error: {0}")]
    EmbeddingError(String),

    #[error("Invalid provider: {0}")]
    InvalidProvider(String),

    #[error("Invalid model: {0}")]
    InvalidModel(String),

    #[error("Network timeout: operation timed out after {0} seconds")]
    Timeout(u64),

    #[error("Command not found: {0}")]
    CommandNotFound(String),

    #[error("Invalid arguments for command '{0}': {1}")]
    InvalidArguments(String, String),

    #[error("Memory slot out of range: {0} (valid range: 0-9)")]
    MemorySlotOutOfRange(u32),

    #[error("File not found: {0}")]
    FileNotFound(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("Rate limit exceeded: {0}")]
    RateLimitExceeded(String),

    #[error("Authentication failed: {0}")]
    AuthenticationFailed(String),

    #[error("Server error: {0}")]
    ServerError(String),

    #[error("Invalid response format: {0}")]
    InvalidResponse(String),

    #[error("Context too large: {0} tokens exceed limit of {1}")]
    ContextTooLarge(usize, usize),

    #[error("Empty conversation history")]
    EmptyHistory,

    #[error("No active session")]
    NoActiveSession,

    #[error("PDF not loaded: {0}")]
    PdfNotLoaded(String),

    #[error("Duplicate PDF: {0}")]
    DuplicatePdf(String),

    #[error("Invalid image format: {0}")]
    InvalidImageFormat(String),

    #[error("Unsupported operation: {0}")]
    UnsupportedOperation(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Internal error: {0}")]
    InternalError(String),
}

impl From<anyhow::Error> for StarlightError {
    fn from(err: anyhow::Error) -> Self {
        StarlightError::InternalError(err.to_string())
    }
}

impl StarlightError {
    /// Check if this is a recoverable error that should be retried
    pub fn is_recoverable(&self) -> bool {
        match self {
            StarlightError::ApiError(e) => {
                // Check error message for indicators of recoverable issues
                e.to_lowercase().contains("timeout")
                    || e.to_lowercase().contains("connection")
                    || e.to_lowercase().contains("network")
                    || e.to_lowercase().contains("500")
                    || e.to_lowercase().contains("502")
                    || e.to_lowercase().contains("503")
                    || e.to_lowercase().contains("504")
            }
            StarlightError::Timeout(_) => true,
            StarlightError::RateLimitExceeded(_) => true,
            StarlightError::ServerError(_) => true,
            _ => false,
        }
    }

    /// Get a user-friendly error message with suggestions
    pub fn user_message(&self) -> String {
        match self {
            StarlightError::ApiError(e) => {
                // Check error message for specific patterns
                let e_lower = e.to_lowercase();
                if e_lower.contains("timeout") {
                    "Request timed out. Please check your network connection and try again."
                        .to_string()
                } else if e_lower.contains("connection") || e_lower.contains("connect") {
                    "Failed to connect to the API. Please check your internet connection."
                        .to_string()
                } else if e_lower.contains("401") || e_lower.contains("unauthorized") {
                    "Authentication failed. Please check your API key.".to_string()
                } else if e_lower.contains("403") || e_lower.contains("forbidden") {
                    "Access forbidden. Your API key may not have permission for this operation."
                        .to_string()
                } else if e_lower.contains("404") || e_lower.contains("not found") {
                    "The requested resource was not found. Please check your configuration."
                        .to_string()
                } else if e_lower.contains("429") || e_lower.contains("rate limit") {
                    "Rate limit exceeded. Please wait a moment before trying again.".to_string()
                } else if e_lower.contains("500")
                    || e_lower.contains("502")
                    || e_lower.contains("503")
                    || e_lower.contains("504")
                {
                    "Server error. Please try again later.".to_string()
                } else {
                    format!("API error: {}", e)
                }
            }
            StarlightError::ConfigError(msg) => {
                format!(
                    "Configuration error: {}. Please check your config.yaml file.",
                    msg
                )
            }
            StarlightError::SessionNotFound(id) => {
                format!(
                    "Session '{}' not found. Use /sessions to list available sessions.",
                    id
                )
            }
            StarlightError::CommandNotFound(cmd) => {
                format!(
                    "Unknown command: '{}'. Use /help for available commands.",
                    cmd
                )
            }
            StarlightError::InvalidArguments(cmd, msg) => {
                format!(
                    "Invalid arguments for '{}': {}. Use /help {} for usage.",
                    cmd, msg, cmd
                )
            }
            StarlightError::NoActiveSession => {
                "No active session. Use /new to create a session or /switch <id> to load one."
                    .to_string()
            }
            StarlightError::PdfNotLoaded(filename) => {
                format!(
                    "PDF '{}' not loaded. Use /addpdf {} to load it.",
                    filename, filename
                )
            }
            StarlightError::ContextTooLarge(count, limit) => {
                format!(
                    "Conversation too large ({} tokens; limit {}). Consider using /compress or /clear to reduce context.",
                    count, limit
                )
            }
            StarlightError::StorageError(e) => {
                format!("Database error: {}. Please check if you have sufficient disk space and permissions.", e)
            }
            _ => self.to_string(),
        }
    }
}

/// Result type alias for convenience
pub type Result<T> = std::result::Result<T, StarlightError>;
