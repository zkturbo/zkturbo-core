#[cfg(feature = "client")]
use reqwest::{Client, Response};
use serde::{Deserialize, Serialize};
use std::time::Duration;

use crate::{Result, SdkError};

pub struct ZkTurboClient {
    client: Client,
    base_url: String,
}

impl ZkTurboClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client");
        
        Self {
            client,
            base_url: base_url.into(),
        }
    }
    
    pub async fn health_check(&self) -> Result<HealthResponse> {
        let url = format!("{}/health", self.base_url);
        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| SdkError::ClientError(e.to_string()))?;
        
        if !response.status().is_success() {
            return Err(SdkError::ClientError(format!(
                "Health check failed with status: {}",
                response.status()
            )));
        }
        
        response
            .json::<HealthResponse>()
            .await
            .map_err(|e| SdkError::ClientError(e.to_string()))
    }
    
    pub async fn setup(&self, request: SetupRequest) -> Result<SetupResponse> {
        let url = format!("{}/api/v1/setup", self.base_url);
        let response = self.client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| SdkError::ClientError(e.to_string()))?;
        
        if !response.status().is_success() {
            return Err(SdkError::ClientError(format!(
                "Setup failed with status: {}",
                response.status()
            )));
        }
        
        response
            .json::<SetupResponse>()
            .await
            .map_err(|e| SdkError::ClientError(e.to_string()))
    }
    
    pub async fn prove(&self, request: ProofRequest) -> Result<ProofResponse> {
        let url = format!("{}/api/v1/prove", self.base_url);
        let response = self.client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| SdkError::ClientError(e.to_string()))?;
        
        if !response.status().is_success() {
            return Err(SdkError::ClientError(format!(
                "Proof generation failed with status: {}",
                response.status()
            )));
        }
        
        response
            .json::<ProofResponse>()
            .await
            .map_err(|e| SdkError::ClientError(e.to_string()))
    }
    
    pub async fn verify(&self, request: VerifyRequest) -> Result<VerifyResponse> {
        let url = format!("{}/api/v1/verify", self.base_url);
        let response = self.client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| SdkError::ClientError(e.to_string()))?;
        
        if !response.status().is_success() {
            return Err(SdkError::ClientError(format!(
                "Verification failed with status: {}",
                response.status()
            )));
        }
        
        response
            .json::<VerifyResponse>()
            .await
            .map_err(|e| SdkError::ClientError(e.to_string()))
    }
    
    pub async fn job_status(&self, job_id: &str) -> Result<JobStatusResponse> {
        let url = format!("{}/api/v1/status/{}", self.base_url, job_id);
        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| SdkError::ClientError(e.to_string()))?;
        
        if !response.status().is_success() {
            return Err(SdkError::ClientError(format!(
                "Status check failed with status: {}",
                response.status()
            )));
        }
        
        response
            .json::<JobStatusResponse>()
            .await
            .map_err(|e| SdkError::ClientError(e.to_string()))
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub service: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SetupRequest {
    pub circuit_type: String,
    pub parameters: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SetupResponse {
    pub setup_id: String,
    pub proving_key_id: String,
    pub verifying_key_id: String,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProofRequest {
    pub circuit_type: String,
    pub witness: serde_json::Value,
    pub proving_key_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProofResponse {
    pub job_id: String,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VerifyRequest {
    pub proof: String,
    pub public_inputs: Vec<String>,
    pub verifying_key_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VerifyResponse {
    pub valid: bool,
    pub verification_time_ms: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JobStatusResponse {
    pub job_id: String,
    pub status: String,
    pub progress: u8,
    pub result: Option<serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_client_creation() {
        let client = ZkTurboClient::new("http://localhost:8080");
        assert!(true);
    }
}