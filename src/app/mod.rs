//! Application runner for the Starlight CLI binary.

mod bootstrap;
mod chat;
mod chat_backend;
mod interactive;
mod mock;
mod pdf_import;
mod single_question;
mod title;

use crate::cli::{show_startup_banner, Cli};
use anyhow::Result;

pub async fn run(cli: Cli) -> Result<()> {
    // Show startup banner if not in single question mode
    if cli.question.is_none() {
        show_startup_banner();
    }

    let mut runtime = match bootstrap::bootstrap(cli)? {
        bootstrap::BootstrapOutcome::Exit => return Ok(()),
        bootstrap::BootstrapOutcome::Continue(runtime) => *runtime,
    };

    // Initialize models for the session
    bootstrap::initialize_models(
        runtime.sessions.session_manager(),
        &runtime.config,
        &runtime.provider_name,
        &runtime.model_name,
    )
    .await?;

    // Handle single question mode
    if let Some(question) = runtime.cli.question.as_deref() {
        single_question::handle_single_question(
            &runtime.config,
            &runtime.provider_name,
            &runtime.model_name,
            question,
        )
        .await?;
        return Ok(());
    }

    // Import PDF if specified
    if let Some(pdf_path) = runtime.cli.import_pdf {
        pdf_import::handle_import_pdf(&pdf_path, runtime.sessions.session_manager()).await?;
    }

    // Interactive chat loop
    interactive::run_interactive_loop(
        runtime.sessions.session_manager(),
        &runtime.config,
        &runtime.provider_name,
        &runtime.model_name,
        runtime.cli.debug,
    )
    .await?;

    Ok(())
}
