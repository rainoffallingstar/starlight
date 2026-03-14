use crate::{
    config::{ChatMessage, ChatRequest, Config, ProviderConfig, ProviderOverride},
    openai::OpenAIClient,
    ui::warning,
};
use futures::StreamExt;
use std::io::{self, Write};

pub enum ChatBackend {
    Mock,
    Live(OpenAIClient),
}

impl ChatBackend {
    pub fn resolve(
        config: &Config,
        effective_provider: &str,
        provider_override: Option<ProviderOverride>,
        debug_mode: bool,
    ) -> Self {
        if effective_provider == "mock" {
            return Self::Mock;
        }

        let provider_cfg: Option<ProviderConfig> = provider_override.map(|o| ProviderConfig {
            baseurl: o.baseurl,
            api_key: o.api_key,
            model: o.model,
            title_model: o.title_model,
            timeout: o.timeout,
            max_retries: o.max_retries,
            retry_backoff: o.retry_backoff,
        });

        let provider_cfg = match provider_cfg {
            Some(cfg) => Some(cfg),
            None => config.get_provider(effective_provider).ok().cloned(),
        };

        let Some(provider_cfg) = provider_cfg else {
            if debug_mode {
                eprintln!(
                    "{} Provider config error: provider '{}' not found",
                    warning("⚠"),
                    effective_provider
                );
            }
            return Self::Mock;
        };

        match OpenAIClient::new(provider_cfg.api_key, provider_cfg.baseurl) {
            Ok(client) => Self::Live(client),
            Err(e) => {
                if debug_mode {
                    eprintln!("{} Client init error: {e}", warning("⚠"));
                }
                Self::Mock
            }
        }
    }

    pub async fn stream_to_stdout(
        &self,
        request: ChatRequest,
        debug_mode: bool,
    ) -> anyhow::Result<String> {
        match self {
            ChatBackend::Mock => Ok(String::new()),
            ChatBackend::Live(client) => {
                let mut response_content = String::new();
                let mut response = match client.chat_completion_stream(request).await {
                    Ok(r) => r,
                    Err(e) => {
                        if debug_mode {
                            eprintln!("{} API request failed: {e}", warning("⚠"));
                        }
                        return Ok(String::new());
                    }
                };

                while let Some(chunk_result) = response.next().await {
                    let chunk = match chunk_result {
                        Ok(c) => c,
                        Err(e) => {
                            if debug_mode {
                                eprintln!("{} Stream error: {e}", warning("⚠"));
                            }
                            break;
                        }
                    };
                    print!("{}", chunk.content);
                    io::stdout().flush()?;
                    response_content.push_str(&chunk.content);
                }

                Ok(response_content)
            }
        }
    }
}

pub fn build_chat_request(model: String, messages: Vec<ChatMessage>) -> ChatRequest {
    ChatRequest {
        model,
        messages,
        temperature: None,
        max_tokens: None,
        stream: true,
    }
}
