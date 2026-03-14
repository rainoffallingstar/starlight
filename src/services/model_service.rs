use crate::{
    config::{Config, ModelInfo},
    openai::OpenAIClient,
    session::SessionManager,
    ui::{error_msg, info, primary, success, warning},
};
use anyhow::Result;
use chrono::Utc;
use std::time::Duration;

/// Model service for handling model querying and caching
pub struct ModelService {
    timeout: Duration,
    max_retries: u32,
}

impl ModelService {
    const QUERY_FAILURE_COOLDOWN_SECS: i64 = 300;
    const QUERY_FAILURE_AT_KEY: &'static str = "models_query_failed_at";

    pub fn new() -> Self {
        Self {
            timeout: Duration::from_secs(30),
            max_retries: 3,
        }
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Initialize session with automatic model querying and graceful degradation
    pub async fn initialize_session_with_models(
        &self,
        session_manager: &mut SessionManager,
        config: &Config,
        provider_name: &str,
        model_name: &str,
    ) -> Result<()> {
        if self.should_skip_query_due_to_recent_failure(session_manager) {
            if let Some(session) = session_manager.current_session() {
                if session.get_cached_models().is_some() {
                    println!(
                        "{} Skipping model query (recent failure; retrying later)",
                        warning("⚠")
                    );
                    return Ok(());
                }
            }
        }

        // Check if session already has fresh cached models
        if let Some(session) = session_manager.current_session() {
            if let Some(cached_models) = session.get_cached_models() {
                // Check if any model is stale (older than 24 hours)
                let has_stale = cached_models.iter().any(|m| m.is_stale());
                if !has_stale {
                    println!("✓ Using cached models (refreshed within 24 hours)");
                    return Ok(());
                }
            }
        }

        self.query_and_cache_models(session_manager, config, provider_name, model_name)
            .await
    }

    /// Query models from API and cache them
    async fn query_and_cache_models(
        &self,
        session_manager: &mut SessionManager,
        config: &Config,
        provider_name: &str,
        model_name: &str,
    ) -> Result<()> {
        println!(
            "🔄 Querying available models from {}...",
            info(provider_name)
        );

        let start_time = std::time::Instant::now();

        // Mock provider should never hit the network.
        if provider_name == "mock" {
            let mut models = vec![ModelInfo::new(model_name.to_string())];
            if model_name != "mock-model" {
                models.push(ModelInfo::new("mock-model".to_string()));
            }

            if let Some(session) = session_manager.current_session_mut() {
                session.set_cached_models(models);
            }

            println!("{} Mock mode: using built-in model list", success("✓"));
            return Ok(());
        }

        // Determine the client to use (session override or global config)
        let (client, display_name) = if let Some(session) = session_manager.current_session() {
            if session.has_provider_override() {
                if let Some(provider_override) = session.get_provider_override() {
                    let client = OpenAIClient::from_override(&provider_override)?;
                    (
                        client,
                        format!("{} (session override)", provider_override.provider_name),
                    )
                } else {
                    println!("⚠️ Warning: Failed to get provider override from session");
                    let provider = config.get_provider(provider_name)?;
                    let client =
                        OpenAIClient::new(provider.api_key.clone(), provider.baseurl.clone())?;
                    (client, provider_name.to_string())
                }
            } else {
                let provider = config.get_provider(provider_name)?;
                let client = OpenAIClient::new(provider.api_key.clone(), provider.baseurl.clone())?;
                (client, provider_name.to_string())
            }
        } else {
            let provider = config.get_provider(provider_name)?;
            let client = OpenAIClient::new(provider.api_key.clone(), provider.baseurl.clone())?;
            (client, provider_name.to_string())
        };

        // Query models with timeout and retries
        let models = match self.query_models_with_retry(&client, &display_name).await {
            Ok(models) => models,
            Err(e) => {
                println!(
                    "{} Failed to query models; continuing without cache: {}",
                    warning("⚠"),
                    e
                );
                self.mark_query_failure_and_cache_fallback(session_manager, model_name);
                let _ = session_manager.save_current_session();
                return Ok(());
            }
        };
        let models_len = models.len();

        let elapsed = start_time.elapsed();

        if models.is_empty() {
            println!("{} No models returned from API", warning("⚠"));
            return Ok(());
        }

        // Cache models in session
        if let Some(session) = session_manager.current_session_mut() {
            session.set_cached_models(models);
        }
        let _ = session_manager.save_current_session();

        println!(
            "{} Found {} models from {} in {:.2}s",
            success("✓"),
            models_len,
            primary(&display_name),
            elapsed.as_secs_f32()
        );

        Ok(())
    }

    /// Query models with retry logic
    async fn query_models_with_retry(
        &self,
        client: &OpenAIClient,
        display_name: &str,
    ) -> Result<Vec<ModelInfo>> {
        let mut last_error = None;

        for attempt in 1..=self.max_retries {
            match tokio::time::timeout(self.timeout, client.list_models()).await {
                Ok(Ok(models)) => return Ok(models),
                Ok(Err(e)) => {
                    last_error = Some(anyhow::anyhow!("API error: {}", e));
                    if attempt < self.max_retries {
                        println!(
                            "{} Attempt {} failed, retrying in 2s...",
                            warning("⚠"),
                            attempt
                        );
                        tokio::time::sleep(Duration::from_secs(2)).await;
                    }
                }
                Err(_) => {
                    last_error = Some(anyhow::anyhow!(
                        "Timeout after {} seconds",
                        self.timeout.as_secs()
                    ));
                    if attempt < self.max_retries {
                        println!(
                            "{} Timeout on attempt {}, retrying...",
                            warning("⚠"),
                            attempt
                        );
                        tokio::time::sleep(Duration::from_secs(2)).await;
                    }
                }
            }
        }

        println!(
            "{} Failed to query models from {} after {} attempts",
            error_msg("✗"),
            display_name,
            self.max_retries
        );

        Err(last_error.unwrap_or_else(|| anyhow::anyhow!("Unknown error")))
    }

    fn should_skip_query_due_to_recent_failure(&self, session_manager: &SessionManager) -> bool {
        let Some(session) = session_manager.current_session() else {
            return false;
        };
        let Some(ts) = session
            .metadata
            .get(Self::QUERY_FAILURE_AT_KEY)
            .and_then(|v| v.as_str())
        else {
            return false;
        };
        let Ok(last) = chrono::DateTime::parse_from_rfc3339(ts) else {
            return false;
        };
        let last = last.with_timezone(&Utc);
        let age = Utc::now().signed_duration_since(last).num_seconds();
        (0..Self::QUERY_FAILURE_COOLDOWN_SECS).contains(&age)
    }

    fn mark_query_failure_and_cache_fallback(
        &self,
        session_manager: &mut SessionManager,
        model_name: &str,
    ) {
        let Some(session) = session_manager.current_session_mut() else {
            return;
        };

        session.metadata.insert(
            Self::QUERY_FAILURE_AT_KEY.to_string(),
            serde_json::Value::String(Utc::now().to_rfc3339()),
        );

        // Cache a minimal list but mark it stale so we retry later (after the cooldown).
        let stale_at = chrono::Utc::now() - chrono::Duration::hours(25);
        let mut models = vec![ModelInfo::new(model_name.to_string())];
        for m in &mut models {
            m.cached_at = stale_at;
        }
        session.set_cached_models(models);
    }
}

impl Default for ModelService {
    fn default() -> Self {
        Self::new()
    }
}
