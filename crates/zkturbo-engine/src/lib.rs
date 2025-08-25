#![doc = include_str!("../README.md")]
// TODO: Re-enable after adding all documentation
// #![deny(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod circuits;
pub mod groth16;
pub mod plonk;
pub mod utils;

#[cfg(feature = "cuda")]
pub mod gpu;

#[cfg(feature = "opencl")]
pub mod gpu;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum ZkTurboError {
    #[error("Invalid proof")]
    InvalidProof,
    
    #[error("Circuit synthesis error: {0}")]
    SynthesisError(String),
    
    #[error("Setup error: {0}")]
    SetupError(String),
    
    #[error("Verification error: {0}")]
    VerificationError(String),
    
    #[error("GPU error: {0}")]
    GpuError(String),
    
    #[error("Serialization error: {0}")]
    SerializationError(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, ZkTurboError>;

pub struct ZkTurboEngine {
    config: EngineConfig,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EngineConfig {
    pub num_threads: Option<usize>,
    pub use_gpu: bool,
    pub gpu_device_id: Option<u32>,
    pub memory_pool_size: usize,
    pub cache_size: usize,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            num_threads: None,
            use_gpu: false,
            gpu_device_id: None,
            memory_pool_size: 1024 * 1024 * 1024, // 1GB
            cache_size: 256 * 1024 * 1024, // 256MB
        }
    }
}

impl ZkTurboEngine {
    pub fn new(config: EngineConfig) -> Self {
        #[cfg(feature = "parallel")]
        if let Some(threads) = config.num_threads {
            rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build_global()
                .ok();
        }
        
        Self { config }
    }
    
    pub fn with_default_config() -> Self {
        Self::new(EngineConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_engine_creation() {
        let engine = ZkTurboEngine::with_default_config();
        assert!(!engine.config.use_gpu);
    }
}