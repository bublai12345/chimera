use anyhow::Result;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod indexer;
mod processing;
mod rpc;

use chimera_common::config::read_config;
use indexer::Indexer;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Starting Chimera Indexer");

    // Load configuration and create the indexer
    let config = read_config("CHIMERA_INDEXER_CONFIG_FILE").await?;
    let indexer = Indexer::new(config).await?;
    indexer.run().await?;

    info!("Indexer shutting down");
    Ok(())
}
