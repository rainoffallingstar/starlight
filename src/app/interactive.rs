use crate::{
    command_processor::{CommandContext, CommandProcessor, CommandResult},
    config::Config,
    session::SessionManager,
    ui::{info, primary, success, warning},
};
use anyhow::Result;
use std::io::{self, Write};

pub async fn run_interactive_loop(
    session_manager: &mut SessionManager,
    config: &Config,
    provider_name: &str,
    model_name: &str,
    debug_mode: bool,
) -> Result<()> {
    let command_processor = CommandProcessor::new();

    loop {
        // Prompt for input
        print!("\n{} ", primary("❯"));
        io::stdout().flush()?;

        let mut input = String::new();
        let bytes_read = io::stdin().read_line(&mut input)?;
        if bytes_read == 0 {
            println!();
            break;
        }
        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        if input.starts_with('/') {
            // Support chaining multiple slash commands in one line, e.g.:
            //   /setprovider mock key && /testprovider
            let mut should_exit = None;
            for part in input.split("&&") {
                let part = part.trim();
                if part.is_empty() {
                    continue;
                }

                if !part.starts_with('/') {
                    continue;
                }

                let context = CommandContext {
                    session_manager,
                    config,
                    debug_mode,
                };

                match command_processor.process_command(part, context).await? {
                    CommandResult::Continue => {}
                    CommandResult::Exit(message) => {
                        should_exit = Some(message);
                        break;
                    }
                    CommandResult::NewSession => {
                        println!(
                            "{} New session is not fully implemented in this minimal loop",
                            warning("⚠")
                        );
                    }
                    CommandResult::SwitchSession(session_id) => {
                        println!("{} Switch to session: {}", info("ℹ"), session_id);
                    }
                }
            }

            if let Some(message) = should_exit {
                println!("{}", success(&message));
                break;
            }
            continue;
        }

        super::chat::handle_chat_message(
            session_manager,
            config,
            provider_name,
            model_name,
            input,
            debug_mode,
        )
        .await?;
    }

    Ok(())
}
