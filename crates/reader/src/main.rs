use anyhow::Result;
use axum::{Router, routing::post};
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod api;
mod handler;
mod state;

use chimera_common::config::read_config;
use state::ReaderState;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Starting Chimera Reader");

    // Load configuration
    let config_json = read_config("CHIMERA_READER_CONFIG_FILE").await?;
    let state = ReaderState::from_config(config_json).await?;

    let app = Router::new()
        .route("/:chain_identifier", post(handler::handle_request))
        .with_state(state);
    // .layer(
    //     TraceLayer::new_for_http()
    //         .make_span_with(tower_trace::DefaultMakeSpan::new().level(Level::INFO))
    //         .on_request(tower_trace::DefaultOnRequest::new().level(Level::INFO))
    //         .on_response(tower_trace::DefaultOnResponse::new().level(Level::INFO)),
    // )
    // .layer(TimeoutLayer::new(Duration::from_secs(request_timeout)));

    let listener = TcpListener::bind("0.0.0.0:8669").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
