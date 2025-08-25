#![doc = include_str!("../README.md")]

pub use zkturbo_engine::{
    circuits, groth16, plonk, utils, EngineConfig, ZkTurboEngine, ZkTurboError,
};

#[cfg(feature = "client")]
pub mod client;

pub mod builder;
pub mod prelude;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum SdkError {
    #[error("Engine error: {0}")]
    EngineError(#[from] zkturbo_engine::ZkTurboError),
    
    #[error("Serialization error: {0}")]
    SerializationError(String),
    
    #[error("Client error: {0}")]
    ClientError(String),
    
    #[error("Invalid configuration: {0}")]
    ConfigError(String),
}

pub type Result<T> = std::result::Result<T, SdkError>;

pub struct ZkTurbo {
    engine: ZkTurboEngine,
}

impl ZkTurbo {
    pub fn new() -> Self {
        Self {
            engine: ZkTurboEngine::with_default_config(),
        }
    }
    
    pub fn with_config(config: EngineConfig) -> Self {
        Self {
            engine: ZkTurboEngine::new(config),
        }
    }
    
    pub fn builder() -> builder::ZkTurboBuilder {
        builder::ZkTurboBuilder::new()
    }
}

impl Default for ZkTurbo {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_sdk_creation() {
        let sdk = ZkTurbo::new();
        assert!(true);
    }
    
    #[test]
    fn test_builder() {
        let sdk = ZkTurbo::builder()
            .with_threads(4)
            .build();
        assert!(true);
    }
}