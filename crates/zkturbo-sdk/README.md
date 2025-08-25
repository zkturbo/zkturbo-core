# zkturbo-sdk

Rust SDK for the ZK Turbo proof engine.

## Features

- Simple, ergonomic API for proof generation and verification
- Support for multiple proof systems (Groth16, PLONK)
- Built-in HTTP client for ZK Turbo API
- Builder pattern for configuration

## Usage

### Local Engine

```rust
use zkturbo_sdk::prelude::*;

// Create SDK instance
let sdk = ZkTurbo::builder()
    .with_threads(8)
    .with_gpu(true)
    .build();

// Use the engine directly
let engine = sdk.engine();
```

### API Client

```rust
use zkturbo_sdk::prelude::*;

#[tokio::main]
async fn main() {
    // Create client
    let client = ZkTurboClient::new("http://localhost:8080");
    
    // Check health
    let health = client.health_check().await?;
    println!("Service status: {}", health.status);
    
    // Generate proof
    let request = ProofRequest {
        circuit_type: "groth16".to_string(),
        witness: serde_json::json!({"a": 2, "b": 3}),
        proving_key_id: "pk_123".to_string(),
    };
    
    let response = client.prove(request).await?;
    println!("Job ID: {}", response.job_id);
}
```

## License

Licensed under either Apache 2.0 or MIT at your option.