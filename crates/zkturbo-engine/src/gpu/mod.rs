#[cfg(feature = "cuda")]
pub mod cuda;

#[cfg(feature = "opencl")]
pub mod opencl;

use crate::{Result, ZkTurboError};

pub trait GpuBackend {
    fn initialize(device_id: Option<u32>) -> Result<Self>
    where
        Self: Sized;
    
    fn msm(&self, scalars: &[u8], points: &[u8]) -> Result<Vec<u8>>;
    
    fn ntt(&self, data: &[u8], inverse: bool) -> Result<Vec<u8>>;
    
    fn get_device_info(&self) -> DeviceInfo;
}

#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub name: String,
    pub memory: usize,
    pub compute_units: usize,
    pub max_threads: usize,
}

#[cfg(feature = "cuda")]
pub use cuda::CudaBackend as DefaultGpuBackend;

#[cfg(all(feature = "opencl", not(feature = "cuda")))]
pub use opencl::OpenClBackend as DefaultGpuBackend;

#[cfg(not(any(feature = "cuda", feature = "opencl")))]
pub struct DefaultGpuBackend;

#[cfg(not(any(feature = "cuda", feature = "opencl")))]
impl GpuBackend for DefaultGpuBackend {
    fn initialize(_device_id: Option<u32>) -> Result<Self> {
        Err(ZkTurboError::GpuError(
            "No GPU backend enabled. Enable 'cuda' or 'opencl' feature".to_string()
        ))
    }
    
    fn msm(&self, _scalars: &[u8], _points: &[u8]) -> Result<Vec<u8>> {
        Err(ZkTurboError::GpuError("No GPU backend enabled".to_string()))
    }
    
    fn ntt(&self, _data: &[u8], _inverse: bool) -> Result<Vec<u8>> {
        Err(ZkTurboError::GpuError("No GPU backend enabled".to_string()))
    }
    
    fn get_device_info(&self) -> DeviceInfo {
        DeviceInfo {
            name: "None".to_string(),
            memory: 0,
            compute_units: 0,
            max_threads: 0,
        }
    }
}