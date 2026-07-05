use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "relay-daemon", about = "Relay macOS control-plane daemon")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Print version and protocol info
    Version,
    /// Start the daemon (Phase 1)
    Start {
        #[arg(long, default_value = "127.0.0.1")]
        bind: String,
        #[arg(long, default_value_t = 8765)]
        port: u16,
    },
}
