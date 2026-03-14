//! Configuration management compatible with R version .env format

use crate::api_endpoints::EndpointBuilder;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Main application configuration (R version compatible)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// LLM provider configurations (top-level keys)
    pub openai: Option<ProviderConfig>,
    pub deepseek: Option<ProviderConfig>,
    pub magic: Option<ProviderConfig>,
    pub ollama: Option<ProviderConfig>,
    pub mock: Option<ProviderConfig>,

    /// Global embedding configuration
    pub embedding: Option<EmbeddingConfig>,

    /// Global image generation configuration
    pub imagegen: Option<ImageGenConfig>,
}

/// Configuration for a specific LLM provider
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    /// API base URL
    pub baseurl: String,
    /// API key for authentication
    pub api_key: String,
    /// Default model name
    pub model: String,
    /// Optional model for generating titles
    pub title_model: Option<String>,
    /// Request timeout in seconds
    pub timeout: Option<u64>,
    /// Maximum retry attempts
    pub max_retries: Option<u32>,
    /// Retry backoff base multiplier in seconds
    pub retry_backoff: Option<u64>,
}

/// Embedding configuration for RAG
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingConfig {
    /// API endpoint URL
    pub url: String,
    /// Model name for embeddings
    pub model: String,
    /// API key (optional, falls back to provider key)
    pub api_key: Option<String>,
}

/// Image generation configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageGenConfig {
    /// Base URL for API
    pub base_url: String,
    /// Model name for image generation
    pub model: String,
    /// API key for authentication
    pub api_key: String,
    /// Request timeout in seconds
    pub timeout: Option<u64>,
    /// Polling interval in seconds
    pub poll_interval: Option<u64>,
}

/// Session-level provider override configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderOverride {
    /// Provider name (e.g., "openai", "deepseek")
    pub provider_name: String,
    /// API base URL override
    pub baseurl: String,
    /// API key override for this session
    pub api_key: String,
    /// Model name override
    pub model: String,
    /// Optional model for generating titles
    pub title_model: Option<String>,
    /// Request timeout in seconds
    pub timeout: Option<u64>,
    /// Maximum retry attempts
    pub max_retries: Option<u32>,
    /// Retry backoff base multiplier in seconds
    pub retry_backoff: Option<u64>,
    /// When this override was created
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Model information from API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    /// Model ID
    pub id: String,
    /// Model display name (if available)
    pub name: Option<String>,
    /// Model description (if available)
    pub description: Option<String>,
    /// Maximum context length (if available)
    pub max_context: Option<usize>,
    /// Whether model supports streaming
    pub supports_streaming: Option<bool>,
    /// Whether model supports vision/images
    pub supports_vision: Option<bool>,
    /// Model pricing information (if available)
    pub pricing: Option<ModelPricing>,
    /// When this information was cached
    pub cached_at: chrono::DateTime<chrono::Utc>,
}

/// Model pricing information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelPricing {
    /// Price per 1K input tokens
    pub input_price: Option<f64>,
    /// Price per 1K output tokens
    pub output_price: Option<f64>,
    /// Currency code
    pub currency: Option<String>,
}

impl Config {
    /// Load configuration from standard locations (installation directory first, then current directory)
    pub fn load() -> anyhow::Result<Self> {
        // First try installation directory (~/.config/starlight/)
        if let Some(config_dir) = get_installation_config_dir() {
            for candidate in [config_dir.join(".env"), config_dir.join("config.yaml")] {
                if candidate.exists() {
                    let content = fs::read_to_string(&candidate)?;
                    let mut config: Config = serde_yaml::from_str(&content)?;
                    config.expand_env_vars()?;
                    return Ok(Self::merge_with_defaults(config));
                }
            }
        }

        // Then try current directory (for development/portability)
        if Path::new(".env").exists() {
            let content = fs::read_to_string(".env")?;
            let mut config: Config = serde_yaml::from_str(&content)?;
            config.expand_env_vars()?;
            return Ok(Self::merge_with_defaults(config));
        }

        if Path::new("config.yaml").exists() {
            let content = fs::read_to_string("config.yaml")?;
            let mut config: Config = serde_yaml::from_str(&content)?;
            config.expand_env_vars()?;
            return Ok(Self::merge_with_defaults(config));
        }

        // Return default config if no file found
        Ok(Self::default())
    }

    /// Load configuration from a specific directory
    pub fn load_from_dir<P: AsRef<Path>>(config_dir: P) -> anyhow::Result<Self> {
        let config_dir = config_dir.as_ref();

        // Try .env first (R version compatibility)
        let env_path = config_dir.join(".env");
        if env_path.exists() {
            let content = fs::read_to_string(&env_path)?;
            let mut config: Config = serde_yaml::from_str(&content)?;
            config.expand_env_vars()?;
            return Ok(Self::merge_with_defaults(config));
        }

        // Then try config.yaml
        let yaml_path = config_dir.join("config.yaml");
        if yaml_path.exists() {
            let content = fs::read_to_string(&yaml_path)?;
            let mut config: Config = serde_yaml::from_str(&content)?;
            config.expand_env_vars()?;
            return Ok(Self::merge_with_defaults(config));
        }

        Err(anyhow::anyhow!(
            "Configuration file not found in directory: {} (tried .env and config.yaml)",
            config_dir.display()
        ))
    }

    /// Load configuration from specific path
    pub fn load_from(path: &Path) -> anyhow::Result<Self> {
        if !path.exists() {
            return Err(anyhow::anyhow!(
                "Configuration file not found: {}",
                path.display()
            ));
        }

        let content = fs::read_to_string(path)?;
        let mut config: Config = serde_yaml::from_str(&content)?;
        config.expand_env_vars()?;
        Ok(Self::merge_with_defaults(config))
    }

    fn merge_with_defaults(mut loaded: Config) -> Config {
        let defaults = Config::default();

        loaded.openai = loaded.openai.or(defaults.openai);
        loaded.deepseek = loaded.deepseek.or(defaults.deepseek);
        loaded.magic = loaded.magic.or(defaults.magic);
        loaded.ollama = loaded.ollama.or(defaults.ollama);
        loaded.mock = loaded.mock.or(defaults.mock);

        loaded.embedding = loaded.embedding.or(defaults.embedding);
        loaded.imagegen = loaded.imagegen.or(defaults.imagegen);

        loaded
    }

    /// Expand environment variables in configuration
    fn expand_env_vars(&mut self) -> anyhow::Result<()> {
        // Helper function to expand environment variables
        let expand_var = |var_str: &str| -> String {
            if var_str.starts_with("${") && var_str.ends_with('}') {
                let var_name = &var_str[2..var_str.len() - 1];
                std::env::var(var_name).unwrap_or_else(|_| var_str.to_string())
            } else {
                var_str.to_string()
            }
        };

        // Expand in all provider configs
        if let Some(ref mut openai) = self.openai {
            openai.api_key = expand_var(&openai.api_key);
        }
        if let Some(ref mut deepseek) = self.deepseek {
            deepseek.api_key = expand_var(&deepseek.api_key);
        }
        if let Some(ref mut magic) = self.magic {
            magic.api_key = expand_var(&magic.api_key);
        }
        if let Some(ref mut ollama) = self.ollama {
            ollama.api_key = expand_var(&ollama.api_key);
        }
        if let Some(ref mut mock) = self.mock {
            mock.api_key = expand_var(&mock.api_key);
        }

        // Expand in embedding config
        if let Some(ref mut embedding) = self.embedding {
            if let Some(ref mut api_key) = embedding.api_key {
                *api_key = expand_var(api_key);
            }
        }

        // Expand in imagegen config
        if let Some(ref mut imagegen) = self.imagegen {
            imagegen.api_key = expand_var(&imagegen.api_key);
        }

        Ok(())
    }

    /// Get available provider names
    pub fn get_providers(&self) -> Vec<&str> {
        let mut providers = Vec::new();
        if self.openai.is_some() {
            providers.push("openai");
        }
        if self.deepseek.is_some() {
            providers.push("deepseek");
        }
        if self.magic.is_some() {
            providers.push("magic");
        }
        if self.ollama.is_some() {
            providers.push("ollama");
        }
        if self.mock.is_some() {
            providers.push("mock");
        }
        providers
    }

    /// Get provider configuration by name
    pub fn get_provider(&self, name: &str) -> anyhow::Result<&ProviderConfig> {
        match name {
            "openai" => self.openai.as_ref(),
            "deepseek" => self.deepseek.as_ref(),
            "magic" => self.magic.as_ref(),
            "ollama" => self.ollama.as_ref(),
            "mock" => self.mock.as_ref(),
            _ => None,
        }
        .ok_or_else(|| anyhow::anyhow!("Provider '{}' not found in configuration", name))
    }

    /// Get default provider (tries openai -> deepseek -> first available)
    pub fn get_default_provider(&self) -> anyhow::Result<String> {
        // Try common providers in order
        if self.openai.is_some() {
            return Ok("openai".to_string());
        }
        if self.deepseek.is_some() {
            return Ok("deepseek".to_string());
        }
        if self.magic.is_some() {
            return Ok("magic".to_string());
        }
        if self.ollama.is_some() {
            return Ok("ollama".to_string());
        }
        if self.mock.is_some() {
            return Ok("mock".to_string());
        }

        Err(anyhow::anyhow!("No providers configured"))
    }

    /// Get embedding config (falls back to provider config if not specified)
    pub fn get_embedding_config(&self, provider_name: &str) -> anyhow::Result<EmbeddingConfig> {
        if let Some(embedding) = &self.embedding {
            let mut config = embedding.clone();
            // If embedding doesn't have api_key, use provider's
            if config.api_key.is_none() {
                if let Ok(provider) = self.get_provider(provider_name) {
                    config.api_key = Some(provider.api_key.clone());
                }
            }
            Ok(config)
        } else {
            // Create embedding config from provider
            let provider = self.get_provider(provider_name)?;
            Ok(EmbeddingConfig {
                url: provider.baseurl.replace("/chat/completions", "/embeddings"),
                model: "text-embedding-3-small".to_string(),
                api_key: Some(provider.api_key.clone()),
            })
        }
    }

    /// Get image generation config
    pub fn get_imagegen_config(&self) -> anyhow::Result<&ImageGenConfig> {
        self.imagegen
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Image generation not configured"))
    }

    /// Merge provider override with global configuration
    pub fn merge_provider_override(&self, provider_override: &ProviderOverride) -> ProviderConfig {
        // Start with base config from the provider's global config if it exists
        let base_config = match provider_override.provider_name.as_str() {
            "openai" => self.openai.as_ref(),
            "deepseek" => self.deepseek.as_ref(),
            "magic" => self.magic.as_ref(),
            "ollama" => self.ollama.as_ref(),
            "mock" => self.mock.as_ref(),
            _ => None,
        };

        // Use base config values as defaults, override with session values
        ProviderConfig {
            baseurl: provider_override.baseurl.clone(),
            api_key: provider_override.api_key.clone(),
            model: provider_override.model.clone(),
            title_model: provider_override
                .title_model
                .clone()
                .or_else(|| base_config.and_then(|c| c.title_model.clone())),
            timeout: provider_override
                .timeout
                .or_else(|| base_config.and_then(|c| c.timeout)),
            max_retries: provider_override
                .max_retries
                .or_else(|| base_config.and_then(|c| c.max_retries)),
            retry_backoff: provider_override
                .retry_backoff
                .or_else(|| base_config.and_then(|c| c.retry_backoff)),
        }
    }

    /// Check if a provider exists in global configuration
    pub fn has_provider(&self, provider_name: &str) -> bool {
        match provider_name {
            "openai" => self.openai.is_some(),
            "deepseek" => self.deepseek.is_some(),
            "magic" => self.magic.is_some(),
            "ollama" => self.ollama.is_some(),
            "mock" => self.mock.is_some(),
            _ => false,
        }
    }

    /// Get provider configuration by name
    pub fn get_provider_config(&self, provider_name: &str) -> Option<&ProviderConfig> {
        match provider_name {
            "openai" => self.openai.as_ref(),
            "deepseek" => self.deepseek.as_ref(),
            "magic" => self.magic.as_ref(),
            "ollama" => self.ollama.as_ref(),
            "mock" => self.mock.as_ref(),
            _ => None,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            openai: Some(ProviderConfig {
                baseurl: "https://api.openai.com/v1".to_string(),
                api_key: "${OPENAI_API_KEY}".to_string(),
                model: "gpt-4o".to_string(),
                title_model: None,
                timeout: Some(120),
                max_retries: Some(3),
                retry_backoff: Some(2),
            }),
            deepseek: Some(ProviderConfig {
                baseurl: "https://api.deepseek.com/v1".to_string(),
                api_key: "${DEEPSEEK_API_KEY}".to_string(),
                model: "deepseek-chat".to_string(),
                title_model: Some("deepseek-chat".to_string()),
                timeout: Some(120),
                max_retries: Some(3),
                retry_backoff: Some(2),
            }),
            magic: None,
            ollama: None,
            mock: Some(ProviderConfig {
                baseurl: "https://mock-api.example.com".to_string(),
                api_key: "mock-key".to_string(),
                model: "mock-model".to_string(),
                title_model: None,
                timeout: Some(120),
                max_retries: Some(3),
                retry_backoff: Some(2),
            }),
            embedding: Some(EmbeddingConfig {
                url: "https://api.siliconflow.cn/v1/embeddings".to_string(),
                model: "BAAI/bge-m3".to_string(),
                api_key: Some("${SILICONFLOW_API_KEY}".to_string()),
            }),
            imagegen: Some(ImageGenConfig {
                base_url: "https://api.openai.com/v1".to_string(),
                model: "dall-e-3".to_string(),
                api_key: "${OPENAI_API_KEY}".to_string(),
                timeout: Some(300),
                poll_interval: Some(5),
            }),
        }
    }
}

/// Chat completion request
#[derive(Debug)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<usize>,
    pub stream: bool,
}

/// Get installation directory configuration directory (~/.config/starlight)
fn get_installation_config_dir() -> Option<PathBuf> {
    if let Some(home_dir) = std::env::var_os("HOME") {
        let config_dir = PathBuf::from(home_dir).join(".config").join("starlight");

        // Create config directory if it doesn't exist
        let _ = fs::create_dir_all(&config_dir);

        Some(config_dir)
    } else {
        None
    }
}

/// Chat message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(),
            content: content.into(),
        }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: "assistant".to_string(),
            content: content.into(),
        }
    }

    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".to_string(),
            content: content.into(),
        }
    }
}

impl ModelInfo {
    /// Create a new model info with minimal data
    pub fn new(id: String) -> Self {
        Self {
            id,
            name: None,
            description: None,
            max_context: None,
            supports_streaming: None,
            supports_vision: None,
            pricing: None,
            cached_at: chrono::Utc::now(),
        }
    }

    /// Get the display name (fallback to ID if name not set)
    pub fn display_name(&self) -> &str {
        self.name.as_deref().unwrap_or(&self.id)
    }

    /// Check if the model supports a specific feature
    pub fn supports(&self, feature: ModelFeature) -> bool {
        match feature {
            ModelFeature::Streaming => self.supports_streaming.unwrap_or(true), // Assume streaming support by default
            ModelFeature::Vision => self.supports_vision.unwrap_or(false),
            ModelFeature::LongContext => self.max_context.is_some_and(|ctx| ctx >= 32000),
        }
    }

    /// Check if the cached model info is stale (older than 24 hours)
    pub fn is_stale(&self) -> bool {
        let now = chrono::Utc::now();
        let duration = now.signed_duration_since(self.cached_at);
        duration.num_hours() >= 24
    }
}

/// Model features that can be checked
#[derive(Debug, Clone, Copy)]
pub enum ModelFeature {
    Streaming,
    Vision,
    LongContext,
}

impl ProviderOverride {
    /// Create a new provider override
    pub fn new(provider_name: String, baseurl: String, api_key: String, model: String) -> Self {
        Self {
            provider_name,
            baseurl,
            api_key,
            model,
            title_model: None,
            timeout: None,
            max_retries: None,
            retry_backoff: None,
            created_at: Some(chrono::Utc::now()),
        }
    }

    /// Create with optional title model
    pub fn with_title_model(
        provider_name: String,
        baseurl: String,
        api_key: String,
        model: String,
        title_model: Option<String>,
    ) -> Self {
        Self {
            provider_name,
            baseurl,
            api_key,
            model,
            title_model,
            timeout: None,
            max_retries: None,
            retry_backoff: None,
            created_at: Some(chrono::Utc::now()),
        }
    }

    /// Get endpoint builder for this provider
    pub fn endpoint_builder(&self) -> EndpointBuilder {
        EndpointBuilder::new(self.baseurl.clone())
    }

    /// Get the chat completions endpoint URL for this provider
    pub fn chat_completions_url(&self) -> String {
        self.endpoint_builder().chat_completions()
    }

    /// Get the models endpoint URL for this provider
    pub fn models_url(&self) -> String {
        self.endpoint_builder().models()
    }

    /// Get the embeddings endpoint URL for this provider
    pub fn embeddings_url(&self) -> String {
        self.endpoint_builder().embeddings()
    }

    /// Get the images generations endpoint URL for this provider
    pub fn images_url(&self) -> String {
        self.endpoint_builder().images()
    }
}

impl ProviderConfig {
    /// Get endpoint builder for this provider
    pub fn endpoint_builder(&self) -> EndpointBuilder {
        EndpointBuilder::new(self.baseurl.clone())
    }

    /// Get the chat completions endpoint URL for this provider
    pub fn chat_completions_url(&self) -> String {
        self.endpoint_builder().chat_completions()
    }

    /// Get the models endpoint URL for this provider
    pub fn models_url(&self) -> String {
        self.endpoint_builder().models()
    }

    /// Get the embeddings endpoint URL for this provider
    pub fn embeddings_url(&self) -> String {
        self.endpoint_builder().embeddings()
    }

    /// Get the images generations endpoint URL for this provider
    pub fn images_url(&self) -> String {
        self.endpoint_builder().images()
    }
}
