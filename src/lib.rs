//! Starlight CLI Library
//!
//! This library provides the core functionality for the Starlight CLI application,
//! including RAG (Retrieval-Augmented Generation), session management,
//! and LLM provider abstractions.

pub mod api_endpoints;
pub mod app;
pub mod async_io;
pub mod cache;
pub mod cli;
pub mod command_parser;
pub mod command_processor;
pub mod config;
pub mod error;
pub mod image;
pub mod openai;
pub mod rag;
pub mod retry;
pub mod services;
pub mod session;
pub mod session_manager;
pub mod storage;
pub mod ui;

// Re-export commonly used types
pub use async_io::{AsyncTaskManager, BufferPool, ConcurrentFileReader};
pub use cache::{CacheKey, CacheManager, TimedCache};
pub use cli::{get_model_name, get_provider_name, load_config, show_startup_banner, Cli};
pub use command_parser::{CommandParser, ParsedCommand};
pub use config::{ChatMessage, ChatRequest, Config, ModelInfo, ProviderOverride};
pub use error::{Result, StarlightError};
pub use openai::{ChatResponse, OpenAIClient, StreamChunk};
pub use retry::{quick_retry, retry_with_config, slow_retry, RetryConfig};
pub use services::{CacheEntry, CacheService, ModelService};
pub use session::{Session, SessionManager};
pub use ui::*;
