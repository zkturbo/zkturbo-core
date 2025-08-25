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
pub struct SetupRequest {
    pub circuit_type: String,
    pub parameters: serde_json::Value,
}

#[derive(Debug, Serialize)]
pub struct SetupResponse {
    pub setup_id: String,
    pub proving_key_id: String,
    pub verifying_key_id: String,
    pub message: String,
}

pub async fn create_setup(
    State(_state): State<AppState>,
    Json(request): Json<SetupRequest>,
) -> impl IntoResponse {
    let setup_id = Uuid::new_v4().to_string();
    let proving_key_id = Uuid::new_v4().to_string();
    let verifying_key_id = Uuid::new_v4().to_string();
    
    tracing::info!(
        "Creating setup {} for circuit type {}",
        setup_id,
        request.circuit_type
    );
    
    let response = SetupResponse {
        setup_id,
        proving_key_id,
        verifying_key_id,
        message: format!("Setup created for circuit type: {}", request.circuit_type),
    };
    
    (StatusCode::CREATED, Json(response))
}