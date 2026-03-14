//! API endpoint standardization for OpenAI-compatible providers

use std::fmt;

/// Unified endpoint builder for OpenAI-compatible APIs
#[derive(Debug, Clone)]
pub struct EndpointBuilder {
    base_url: String,
}

impl EndpointBuilder {
    /// Create a new endpoint builder with a base URL
    /// Ensures the URL has the proper /v1 prefix
    pub fn new(mut base_url: String) -> Self {
        // Remove trailing slash
        base_url = base_url.trim_end_matches('/').to_string();

        // Normalize legacy configs that store a full endpoint URL.
        // (The R implementation historically used `/chat/completions` as `baseurl`.)
        for suffix in [
            "/chat/completions",
            "/embeddings",
            "/models",
            "/images/generations",
        ] {
            if base_url.ends_with(suffix) {
                base_url = base_url.trim_end_matches(suffix).to_string();
                break;
            }
        }

        // Ensure /v1 prefix exists (but don't double-add if already present)
        if !base_url.ends_with("/v1") && !base_url.contains("/v1/") {
            // If URL already has a version path (like `/v2`), don't modify.
            let has_version_segment = base_url.split('/').any(|segment| {
                let Some(rest) = segment.strip_prefix('v') else {
                    return false;
                };
                !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit())
            });

            if !has_version_segment {
                base_url = format!("{}/v1", base_url);
            }
        }

        Self { base_url }
    }

    /// Get the chat completions endpoint
    pub fn chat_completions(&self) -> String {
        format!("{}/chat/completions", self.base_url)
    }

    /// Get the models endpoint
    pub fn models(&self) -> String {
        format!("{}/models", self.base_url)
    }

    /// Get the embeddings endpoint
    pub fn embeddings(&self) -> String {
        format!("{}/embeddings", self.base_url)
    }

    /// Get the images generations endpoint
    pub fn images(&self) -> String {
        format!("{}/images/generations", self.base_url)
    }

    /// Get the base URL (with /v1 prefix guaranteed)
    pub fn base_url(&self) -> &str {
        &self.base_url
    }
}

impl fmt::Display for EndpointBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.base_url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_endpoint_builder_without_v1() {
        let builder = EndpointBuilder::new("https://api.openai.com".to_string());
        assert_eq!(builder.base_url(), "https://api.openai.com/v1");
        assert_eq!(
            builder.chat_completions(),
            "https://api.openai.com/v1/chat/completions"
        );
        assert_eq!(builder.models(), "https://api.openai.com/v1/models");
        assert_eq!(builder.embeddings(), "https://api.openai.com/v1/embeddings");
        assert_eq!(
            builder.images(),
            "https://api.openai.com/v1/images/generations"
        );
    }

    #[test]
    fn test_endpoint_builder_with_v1() {
        let builder = EndpointBuilder::new("https://api.deepseek.com/v1".to_string());
        assert_eq!(builder.base_url(), "https://api.deepseek.com/v1");
        assert_eq!(
            builder.chat_completions(),
            "https://api.deepseek.com/v1/chat/completions"
        );
    }

    #[test]
    fn test_endpoint_builder_with_trailing_slash() {
        let builder = EndpointBuilder::new("https://api.openai.com/".to_string());
        assert_eq!(builder.base_url(), "https://api.openai.com/v1");
    }

    #[test]
    fn test_endpoint_builder_with_v2() {
        let builder = EndpointBuilder::new("https://api.example.com/v2".to_string());
        assert_eq!(builder.base_url(), "https://api.example.com/v2");
    }

    #[test]
    fn test_endpoint_builder_with_chat_completions_url() {
        let builder =
            EndpointBuilder::new("https://api.openai.com/v1/chat/completions".to_string());
        assert_eq!(builder.base_url(), "https://api.openai.com/v1");
        assert_eq!(
            builder.chat_completions(),
            "https://api.openai.com/v1/chat/completions"
        );
    }

    #[test]
    fn test_endpoint_builder_with_embeddings_url() {
        let builder = EndpointBuilder::new("https://api.openai.com/v1/embeddings".to_string());
        assert_eq!(builder.base_url(), "https://api.openai.com/v1");
        assert_eq!(builder.embeddings(), "https://api.openai.com/v1/embeddings");
    }
}
