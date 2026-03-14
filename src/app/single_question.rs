use crate::{
    app::mock::mock_text_response, config::Config, openai::OpenAIClient, ui::primary, ChatMessage,
};
use anyhow::Result;
use futures::StreamExt;
use std::io::{self, Write};

pub async fn handle_single_question(
    config: &Config,
    provider_name: &str,
    model_name: &str,
    question: &str,
) -> Result<()> {
    let provider = config.get_provider(provider_name)?;
    let client = OpenAIClient::new(provider.api_key.clone(), provider.baseurl.clone())?;

    println!("\n{} {}", primary("Q:"), question);

    let messages = vec![ChatMessage::user(question)];

    // Deterministic fallback for offline/mock runs
    let fallback = || {
        println!("{} ", primary("A:"));
        println!("{}\n", mock_text_response(question));
    };

    let request = crate::config::ChatRequest {
        model: model_name.to_string(),
        messages,
        temperature: None,
        max_tokens: None,
        stream: true,
    };

    let mut response = match client.chat_completion_stream(request).await {
        Ok(r) => r,
        Err(_) => {
            fallback();
            return Ok(());
        }
    };

    println!("{} ", primary("A:"));
    while let Some(chunk) = response.next().await {
        let chunk = match chunk {
            Ok(c) => c,
            Err(_) => break,
        };
        print!("{}", chunk.content);
        io::stdout().flush()?;
    }

    println!("\n");
    Ok(())
}
