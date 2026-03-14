//! Starlight CLI - Binary entrypoint
use clap::Parser;
use starlight_minimal::{app, Cli};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    app::run(cli).await
}
