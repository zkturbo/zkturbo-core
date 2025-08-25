use anyhow::Result;
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

mod handlers;
mod middleware;
mod models;

use handlers::{health, proof, setup, verify};

#[derive(Clone)]
pub struct AppState {
    pub engine: Arc<zkturbo_engine::ZkTurboEngine>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .with_target(false)
        .finish();
    
    tracing::subscriber::set_global_default(subscriber)?;
    
    let engine = zkturbo_engine::ZkTurboEngine::with_default_config();
    let state = AppState {
        engine: Arc::new(engine),
    };
    
    let app = Router::new()
        .route("/health", get(health::check))
        .route("/api/v1/setup", post(setup::create_setup))
        .route("/api/v1/prove", post(proof::generate_proof))
        .route("/api/v1/verify", post(verify::verify_proof))
        .route("/api/v1/status/:job_id", get(handlers::status::get_status))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state);
    
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    info!("🚀 ZK Turbo API server listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}