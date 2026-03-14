use crate::{
    cli::{get_model_name, get_provider_name, load_config, Cli},
    config::Config,
    services::ModelService,
    session::SessionManager,
    session_manager::SessionLifecycleManager,
};
use anyhow::Result;

pub enum BootstrapOutcome {
    Exit,
    Continue(Box<Runtime>),
}

pub struct Runtime {
    pub cli: Cli,
    pub config: Config,
    pub provider_name: String,
    pub model_name: String,
    pub sessions: SessionLifecycleManager,
}

pub fn bootstrap(cli: Cli) -> Result<BootstrapOutcome> {
    // Load configuration
    let config = load_config(&cli);

    // Get provider and model
    let provider_name = get_provider_name(&cli, &config);
    let model_name = get_model_name(&cli, &config, &provider_name)?;

    println!("Using provider: {}", provider_name);
    println!("Using model: {}", model_name);

    // Initialize session manager
    let mut sessions = SessionLifecycleManager::new("chat_logs")?;

    // Handle list sessions
    if cli.list {
        println!("\n📋 Sessions:");
        let sessions_list = sessions.list_sessions()?;

        if sessions_list.is_empty() {
            println!("  No sessions found.");
        } else {
            for (i, session) in sessions_list.iter().enumerate() {
                println!(
                    "  {}. {} ({})",
                    i + 1,
                    session.title,
                    session.last_activity()
                );
                println!("     ID: {}", session.id);
                println!("     Messages: {}\n", session.message_count);
            }
        }
        return Ok(BootstrapOutcome::Exit);
    }

    // Handle session creation or loading.
    // Tests (and the legacy R version) assume sessions persist across CLI invocations, so by
    // default we load the most recent session from disk unless `--new` is provided.
    if cli.new {
        sessions.create_new_session(&provider_name, &model_name)?;
    } else {
        let sessions_list = sessions.list_sessions().unwrap_or_default();
        if let Some(latest) = sessions_list.first() {
            let _ = sessions.session_manager().load_session(&latest.id);
        }

        if sessions.session_manager_ref().current_session().is_none() {
            sessions.create_new_session(&provider_name, &model_name)?;
        } else if cli.resume {
            // Resume requested: we already loaded the most recent session if possible.
        }
    }

    Ok(BootstrapOutcome::Continue(
        Runtime {
            cli,
            config,
            provider_name,
            model_name,
            sessions,
        }
        .into(),
    ))
}

pub async fn initialize_models(
    session_manager: &mut SessionManager,
    config: &Config,
    provider_name: &str,
    model_name: &str,
) -> Result<()> {
    let model_service = ModelService::new();
    model_service
        .initialize_session_with_models(session_manager, config, provider_name, model_name)
        .await
}
