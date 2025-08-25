use axum::{http::StatusCode, response::IntoResponse, Json};
use serde_json::json;

pub async fn check() -> impl IntoResponse {
    let health = json!({
        "status": "healthy",
        "version": env!("CARGO_PKG_VERSION"),
        "service": "zkturbo-api",
    });
    
    (StatusCode::OK, Json(health))
}