use crate::{ZkTurbo, EngineConfig};

pub struct ZkTurboBuilder {
    config: EngineConfig,
}

impl ZkTurboBuilder {
    pub fn new() -> Self {
        Self {
            config: EngineConfig::default(),
        }
    }
    
    pub fn with_threads(mut self, threads: usize) -> Self {
        self.config.num_threads = Some(threads);
        self
    }
    
    pub fn with_gpu(mut self, enabled: bool) -> Self {
        self.config.use_gpu = enabled;
        self
    }
    
    pub fn with_gpu_device(mut self, device_id: u32) -> Self {
        self.config.gpu_device_id = Some(device_id);
        self.config.use_gpu = true;
        self
    }
    
    pub fn with_memory_pool(mut self, size: usize) -> Self {
        self.config.memory_pool_size = size;
        self
    }
    
    pub fn with_cache(mut self, size: usize) -> Self {
        self.config.cache_size = size;
        self
    }
    
    pub fn build(self) -> ZkTurbo {
        ZkTurbo::with_config(self.config)
    }
}

impl Default for ZkTurboBuilder {
    fn default() -> Self {
        Self::new()
    }
}