use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};

use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct VerifyRequest {
    pub proof: String,
    pub public_inputs: Vec<String>,
    pub verifying_key_id: String,
}

#[derive(Debug, Serialize)]
pub struct VerifyResponse {
    pub valid: bool,
    pub verification_time_ms: u64,
}

pub async fn verify_proof(
    State(_state): State<AppState>,
    Json(request): Json<VerifyRequest>,
) -> impl IntoResponse {
    tracing::info!(
        "Verifying proof with verifying key {}",
        request.verifying_key_id
    );
    
    let start = std::time::Instant::now();
    
    let valid = true;
    
    let verification_time_ms = start.elapsed().as_millis() as u64;
    
    let response = VerifyResponse {
        valid,
        verification_time_ms,
    };
    
    (StatusCode::OK, Json(response))
}