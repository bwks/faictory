use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "faictory")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(about = "AI Factory Orchestration Framework")]
pub struct Cli {
    /// Path to factory config file
    #[arg(short, long, default_value = "factory.toml")]
    pub config: String,

    /// NATS server URL
    #[arg(long, env = "FAICTORY_NATS_URL", default_value = "nats://127.0.0.1:4222")]
    pub nats_url: String,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Run a factory: spin up VMs, dispatch tasks, collect results
    Run {
        /// Task prompt to send to the agent
        #[arg(short, long)]
        task: Option<String>,

        /// File containing the task prompt
        #[arg(long)]
        task_file: Option<String>,
    },

    /// Run in agent mode (inside the VM)
    Agent {
        /// Factory ID to join
        #[arg(long, env = "FAICTORY_ID")]
        factory_id: String,

        /// Agent name within the factory
        #[arg(long, env = "FAICTORY_AGENT_NAME")]
        agent_name: String,
    },

    /// Show status of a running factory
    Status,

    /// Tear down factory VMs
    Destroy {
        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },
}
