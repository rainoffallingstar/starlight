use crate::config::Config;
use crate::ui::{self, info, success, warning};
use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

/// CLI arguments structure
#[derive(Parser)]
#[command(
    name = "starlight",
    about = "Starlight CLI - A terminal-based AI assistant (Rust Edition)",
    long_about = "A terminal-based LLM client with streaming responses, session management, and RAG capabilities.",
    version,
    author
)]
pub struct Cli {
    /// Configuration file path (YAML format)
    #[arg(
        short,
        long,
        value_name = "FILE",
        help = "Path to configuration file (YAML format)"
    )]
    pub config: Option<PathBuf>,

    /// Configuration directory path
    #[arg(
        long,
        value_name = "DIR",
        help = "Directory containing .env or config.yaml file"
    )]
    pub config_dir: Option<PathBuf>,

    /// Enable debug mode with verbose logging
    #[arg(
        short,
        long,
        help = "Enable debug mode with verbose logging and diagnostics"
    )]
    pub debug: bool,

    /// Single question mode (non-interactive)
    #[arg(
        short,
        long,
        value_name = "QUESTION",
        help = "Ask a single question and exit (non-interactive mode)"
    )]
    pub question: Option<String>,

    /// LLM provider to use
    #[arg(
        short = 'p',
        long,
        value_name = "PROVIDER",
        help = "LLM provider (e.g., openai, deepseek, ollama, magic)"
    )]
    pub provider: Option<String>,

    /// Model to use
    #[arg(
        short = 'm',
        long,
        value_name = "MODEL",
        help = "Model name (e.g., gpt-4, deepseek-chat, llama2)"
    )]
    pub model: Option<String>,

    /// Enable streaming responses
    #[arg(
        short,
        long,
        default_value = "true",
        help = "Enable real-time streaming responses (default: enabled)"
    )]
    pub stream: bool,

    /// Resume last active session
    #[arg(short = 'r', long, help = "Resume the most recent session")]
    pub resume: bool,

    /// Create a new session
    #[arg(short = 'n', long, help = "Start with a fresh new session")]
    pub new: bool,

    /// List all available sessions
    #[arg(long, help = "List all saved sessions and exit")]
    pub list: bool,

    /// Import a PDF file for RAG processing
    #[arg(
        long,
        value_name = "PDF_FILE",
        help = "Import PDF file for RAG (Retrieval-Augmented Generation)"
    )]
    pub import_pdf: Option<PathBuf>,
}

/// Load configuration based on CLI arguments
pub fn load_config(cli: &Cli) -> Config {
    // Load configuration with precedence: specific file > config dir > standard locations
    if let Some(config_path) = &cli.config {
        // Load from specific file
        match crate::config::Config::load_from(config_path) {
            Ok(config) => {
                println!(
                    "{} Configuration loaded from {}",
                    success("✓"),
                    config_path.display()
                );
                config
            }
            Err(e) => {
                println!("{} Failed to load configuration: {}", warning("⚠"), e);
                println!("{} Using default configuration", warning("⚠"));
                crate::config::Config::default()
            }
        }
    } else if let Some(config_dir) = &cli.config_dir {
        // Load from specific directory
        match crate::config::Config::load_from_dir(config_dir) {
            Ok(config) => {
                println!(
                    "{} Configuration loaded from directory {}",
                    success("✓"),
                    config_dir.display()
                );
                config
            }
            Err(e) => {
                println!(
                    "{} Failed to load configuration from directory: {}",
                    warning("⚠"),
                    e
                );
                println!("{} Using default configuration", warning("⚠"));
                crate::config::Config::default()
            }
        }
    } else {
        // Load from standard locations
        match crate::config::Config::load() {
            Ok(config) => {
                println!("{} Configuration loaded successfully", success("✓"));
                config
            }
            Err(e) => {
                println!("{} Failed to load configuration: {}", warning("⚠"), e);
                println!("{} Using default configuration", warning("⚠"));
                crate::config::Config::default()
            }
        }
    }
}

/// Get provider name from CLI arguments with fallback
pub fn get_provider_name(cli: &Cli, config: &Config) -> String {
    match &cli.provider {
        Some(provider) => provider.clone(),
        None => {
            // Try to get from config default
            config.get_default_provider().unwrap_or_else(|_| {
                println!("{}", warning("Warning: No default provider configured"));
                "openai".to_string()
            })
        }
    }
}

/// Get model name from CLI arguments with fallback
pub fn get_model_name(cli: &Cli, config: &Config, provider_name: &str) -> Result<String> {
    if let Some(model) = &cli.model {
        Ok(model.clone())
    } else {
        // Try to get from provider config
        let provider = config.get_provider(provider_name)?;
        Ok(provider.model.clone())
    }
}

/// Show startup banner
pub fn show_startup_banner() {
    ui::print_header("Starlight CLI - Rust Edition");
    println!(
        "{} Welcome to Starlight CLI - A powerful terminal AI assistant",
        success("✓")
    );
    println!("{} Mode: Interactive Chat", info("ℹ"));
    ui::print_separator();
    println!();
}
