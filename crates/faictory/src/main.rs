mod cmd;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::EnvFilter;

use cmd::cli::{Cli, Commands};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();

    match &cli.command {
        Commands::Run { task, task_file } => {
            cmd::run::execute(&cli, task.clone(), task_file.clone()).await
        }
        Commands::Agent {
            factory_id,
            agent_name,
        } => cmd::agent::execute(&cli, factory_id, agent_name).await,
        Commands::Status => cmd::status::execute(&cli).await,
        Commands::Destroy { yes } => cmd::destroy::execute(&cli, *yes).await,
    }
}
