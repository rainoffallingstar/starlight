use crate::{
    app::chat_backend::{build_chat_request, ChatBackend},
    app::mock::mock_chat_response,
    app::title::generate_session_title,
    config::Config,
    session::SessionManager,
    ui::{info, primary},
    ChatMessage,
};
use anyhow::Result;
use std::io::{self, Write};

pub async fn handle_chat_message(
    session_manager: &mut SessionManager,
    config: &Config,
    provider_name: &str,
    _model_name: &str,
    message: &str,
    debug_mode: bool,
) -> Result<()> {
    let (effective_provider, effective_model, messages, provider_override, pdf_count) = {
        let current_session = session_manager
            .current_session_mut()
            .ok_or_else(|| anyhow::anyhow!("No active session"))?;

        current_session.add_message(ChatMessage::user(message));

        let provider_override = current_session.get_provider_override();
        let effective_provider = provider_override
            .as_ref()
            .map(|o| o.provider_name.clone())
            .unwrap_or_else(|| provider_name.to_string());
        let effective_model = current_session.model.clone();
        let messages = current_session.messages.clone();
        let pdf_count = current_session.pdfs.len();

        (
            effective_provider,
            effective_model,
            messages,
            provider_override,
            pdf_count,
        )
    };

    if debug_mode && pdf_count > 0 {
        println!(
            "{} Including RAG context from {} PDFs",
            info("🔍"),
            pdf_count
        );
    }

    println!("\n{} {}", primary("You:"), message);
    println!("\n{} AI:", primary(""));

    let mut response_content = String::new();

    let backend = ChatBackend::resolve(config, &effective_provider, provider_override, debug_mode);

    match backend {
        ChatBackend::Mock => {
            if let Some(session) = session_manager.current_session() {
                response_content = mock_chat_response(session, message);
            }
            print!("{}", response_content);
            io::stdout().flush()?;
            println!("\n");
        }
        ChatBackend::Live(_) => {
            let request = build_chat_request(effective_model, messages);
            response_content = backend.stream_to_stdout(request, debug_mode).await?;
            println!("\n");

            if response_content.trim().is_empty() {
                if let Some(session) = session_manager.current_session() {
                    response_content = mock_chat_response(session, message);
                }
                print!("{}", response_content);
                io::stdout().flush()?;
                println!("\n");
            }
        }
    }

    {
        let current_session = session_manager
            .current_session_mut()
            .ok_or_else(|| anyhow::anyhow!("No active session"))?;
        current_session.add_message(ChatMessage::assistant(response_content.clone()));

        if current_session.title == "New Session" && current_session.messages.len() >= 2 {
            let title = generate_session_title(&current_session.messages)?;
            if debug_mode {
                println!("{} Generated title: {}", info("📝"), title);
            }
            current_session.title = title;
        }
    }

    session_manager.save_current_session()?;
    Ok(())
}
