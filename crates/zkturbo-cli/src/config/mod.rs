use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub engine: EngineConfig,
    pub paths: PathConfig,
    pub network: NetworkConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineConfig {
    pub num_threads: Option<usize>,
    pub use_gpu: bool,
    pub gpu_device_id: Option<u32>,
    pub memory_pool_size: usize,
    pub cache_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathConfig {
    pub data_dir: PathBuf,
    pub keys_dir: PathBuf,
    pub proofs_dir: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub api_endpoint: String,
    pub timeout_secs: u64,
}

impl Default for Config {
    fn default() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let zkturbo_dir = home.join(".zkturbo");
        
        Self {
            engine: EngineConfig {
                num_threads: None,
                use_gpu: false,
                gpu_device_id: None,
                memory_pool_size: 1024 * 1024 * 1024,
                cache_size: 256 * 1024 * 1024,
            },
            paths: PathConfig {
                data_dir: zkturbo_dir.join("data"),
                keys_dir: zkturbo_dir.join("keys"),
                proofs_dir: zkturbo_dir.join("proofs"),
            },
            network: NetworkConfig {
                api_endpoint: "http://localhost:8080".to_string(),
                timeout_secs: 30,
            },
        }
    }
}

impl Config {
    pub fn from_file(path: &str) -> Result<Self> {
        let content = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }
    
    pub fn save(&self, path: &str) -> Result<()> {
        let content = toml::to_string_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }
}

pub fn initialize_config() -> Result<()> {
    let config = Config::default();
    let config_path = dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".zkturbo")
        .join("config.toml");
    
    fs::create_dir_all(config_path.parent().unwrap())?;
    config.save(config_path.to_str().unwrap())?;
    
    Ok(())
}