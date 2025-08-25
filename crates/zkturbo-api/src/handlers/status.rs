use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Serialize;

use crate::AppState;

#[derive(Debug, Serialize)]
pub struct StatusResponse {
    pub job_id: String,
    pub status: String,
    pub progress: u8,
    pub result: Option<serde_json::Value>,
}

pub async fn get_status(
    State(_state): State<AppState>,
    Path(job_id): Path<String>,
) -> impl IntoResponse {
    tracing::info!("Getting status for job {}", job_id);
    
    let response = StatusResponse {
        job_id: job_id.clone(),
        status: "completed".to_string(),
        progress: 100,
        result: Some(serde_json::json!({
            "proof": "mock_proof_data",
            "generation_time_ms": 1234,
        })),
    };
    
    (StatusCode::OK, Json(response))
}