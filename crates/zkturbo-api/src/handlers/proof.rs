use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct ProofRequest {
    pub circuit_type: String,
    pub witness: serde_json::Value,
    pub proving_key_id: String,
}

#[derive(Debug, Serialize)]
pub struct ProofResponse {
    pub job_id: String,
    pub status: String,
    pub message: String,
}

pub async fn generate_proof(
    State(_state): State<AppState>,
    Json(request): Json<ProofRequest>,
) -> impl IntoResponse {
    let job_id = Uuid::new_v4().to_string();
    
    tracing::info!(
        "Starting proof generation job {} for circuit type {}",
        job_id,
        request.circuit_type
    );
    
    let response = ProofResponse {
        job_id: job_id.clone(),
        status: "pending".to_string(),
        message: format!("Proof generation started for circuit type: {}", request.circuit_type),
    };
    
    (StatusCode::ACCEPTED, Json(response))
}