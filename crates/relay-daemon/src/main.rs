use clap::Parser;
use relay_daemon::auth;
use relay_daemon::config;
use relay_daemon::server;
use tracing_subscriber::EnvFilter;

mod cli;
use cli::{Cli, Commands};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(false)
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Version => {
            println!(
                "relay-daemon {} (protocol {})",
                env!("CARGO_PKG_VERSION"),
                relay_protocol::PROTOCOL_VERSION
            );
        }
        Commands::Start { bind, port } => {
            let config = config::ServerConfig {
                bind,
                port,
                auth: auth::DevAuth::from_env(),
            };
            server::run(config).await?;
        }
    }

    Ok(())
}
