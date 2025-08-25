#![allow(unsafe_code)]

use crate::{Result, ZkTurboError};
use crate::gpu::{DeviceInfo, GpuBackend};
use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_void};

#[link(name = "cuda")]
#[link(name = "cudart")]
extern "C" {
    fn cudaGetDeviceCount(count: *mut c_int) -> c_int;
    fn cudaSetDevice(device: c_int) -> c_int;
    fn cudaGetDeviceProperties(prop: *mut CudaDeviceProp, device: c_int) -> c_int;
    fn cudaMalloc(devPtr: *mut *mut c_void, size: usize) -> c_int;
    fn cudaFree(devPtr: *mut c_void) -> c_int;
    fn cudaMemcpy(dst: *mut c_void, src: *const c_void, count: usize, kind: c_int) -> c_int;
    fn cudaDeviceSynchronize() -> c_int;
}

#[repr(C)]
struct CudaDeviceProp {
    name: [c_char; 256],
    total_global_mem: usize,
    shared_mem_per_block: usize,
    regs_per_block: c_int,
    warp_size: c_int,
    mem_pitch: usize,
    max_threads_per_block: c_int,
    max_threads_dim: [c_int; 3],
    max_grid_size: [c_int; 3],
    clock_rate: c_int,
    total_const_mem: usize,
    major: c_int,
    minor: c_int,
    // ... other fields omitted for brevity
}

const CUDA_SUCCESS: c_int = 0;
const CUDA_MEMCPY_HOST_TO_DEVICE: c_int = 1;
const CUDA_MEMCPY_DEVICE_TO_HOST: c_int = 2;

/// CUDA backend for GPU acceleration
pub struct CudaBackend {
    device_id: c_int,
    device_info: DeviceInfo,
}

impl GpuBackend for CudaBackend {
    fn initialize(device_id: Option<u32>) -> Result<Self> {
        unsafe {
            // Get device count
            let mut device_count: c_int = 0;
            let result = cudaGetDeviceCount(&mut device_count);
            
            if result != CUDA_SUCCESS {
                return Err(ZkTurboError::GpuError(
                    format!("Failed to get CUDA device count: {}", result)
                ));
            }
            
            if device_count == 0 {
                return Err(ZkTurboError::GpuError(
                    "No CUDA-capable devices found".to_string()
                ));
            }
            
            let device_id = device_id.unwrap_or(0) as c_int;
            
            if device_id >= device_count {
                return Err(ZkTurboError::GpuError(
                    format!("Invalid device ID: {} (available: 0-{})", 
                            device_id, device_count - 1)
                ));
            }
            
            // Set device
            let result = cudaSetDevice(device_id);
            if result != CUDA_SUCCESS {
                return Err(ZkTurboError::GpuError(
                    format!("Failed to set CUDA device: {}", result)
                ));
            }
            
            // Get device properties
            let mut prop: CudaDeviceProp = std::mem::zeroed();
            let result = cudaGetDeviceProperties(&mut prop, device_id);
            
            if result != CUDA_SUCCESS {
                return Err(ZkTurboError::GpuError(
                    format!("Failed to get device properties: {}", result)
                ));
            }
            
            // Convert device name from C string
            let name_bytes: Vec<u8> = prop.name.iter()
                .take_while(|&&c| c != 0)
                .map(|&c| c as u8)
                .collect();
            let name = String::from_utf8_lossy(&name_bytes).to_string();
            
            let device_info = DeviceInfo {
                name,
                memory: prop.total_global_mem,
                compute_units: (prop.major * 10 + prop.minor) as usize,
                max_threads: prop.max_threads_per_block as usize,
            };
            
            tracing::info!("Initialized CUDA device: {}", device_info.name);
            tracing::info!("  Memory: {} GB", device_info.memory / (1024 * 1024 * 1024));
            tracing::info!("  Compute capability: {}.{}", prop.major, prop.minor);
            
            Ok(CudaBackend {
                device_id,
                device_info,
            })
        }
    }
    
    fn msm(&self, scalars: &[u8], points: &[u8]) -> Result<Vec<u8>> {
        unsafe {
            let scalar_size = scalars.len();
            let point_size = points.len();
            
            // Allocate device memory
            let mut d_scalars: *mut c_void = std::ptr::null_mut();
            let mut d_points: *mut c_void = std::ptr::null_mut();
            let mut d_result: *mut c_void = std::ptr::null_mut();
            
            // Result size (for EC point)
            let result_size = 96; // BLS12-381 G1 point size
            
            // Allocate memory on device
            if cudaMalloc(&mut d_scalars, scalar_size) != CUDA_SUCCESS {
                return Err(ZkTurboError::GpuError("Failed to allocate scalar memory".to_string()));
            }
            
            if cudaMalloc(&mut d_points, point_size) != CUDA_SUCCESS {
                cudaFree(d_scalars);
                return Err(ZkTurboError::GpuError("Failed to allocate point memory".to_string()));
            }
            
            if cudaMalloc(&mut d_result, result_size) != CUDA_SUCCESS {
                cudaFree(d_scalars);
                cudaFree(d_points);
                return Err(ZkTurboError::GpuError("Failed to allocate result memory".to_string()));
            }
            
            // Copy data to device
            if cudaMemcpy(d_scalars, scalars.as_ptr() as *const c_void, 
                         scalar_size, CUDA_MEMCPY_HOST_TO_DEVICE) != CUDA_SUCCESS {
                cudaFree(d_scalars);
                cudaFree(d_points);
                cudaFree(d_result);
                return Err(ZkTurboError::GpuError("Failed to copy scalars to device".to_string()));
            }
            
            if cudaMemcpy(d_points, points.as_ptr() as *const c_void,
                         point_size, CUDA_MEMCPY_HOST_TO_DEVICE) != CUDA_SUCCESS {
                cudaFree(d_scalars);
                cudaFree(d_points);
                cudaFree(d_result);
                return Err(ZkTurboError::GpuError("Failed to copy points to device".to_string()));
            }
            
            // TODO: Launch actual MSM kernel here
            // For now, we'll simulate with a copy
            cudaDeviceSynchronize();
            
            // Allocate result buffer
            let mut result = vec![0u8; result_size];
            
            // Copy result back
            if cudaMemcpy(result.as_mut_ptr() as *mut c_void, d_result,
                         result_size, CUDA_MEMCPY_DEVICE_TO_HOST) != CUDA_SUCCESS {
                cudaFree(d_scalars);
                cudaFree(d_points);
                cudaFree(d_result);
                return Err(ZkTurboError::GpuError("Failed to copy result from device".to_string()));
            }
            
            // Free device memory
            cudaFree(d_scalars);
            cudaFree(d_points);
            cudaFree(d_result);
            
            Ok(result)
        }
    }
    
    fn ntt(&self, data: &[u8], inverse: bool) -> Result<Vec<u8>> {
        unsafe {
            let data_size = data.len();
            
            // Allocate device memory
            let mut d_data: *mut c_void = std::ptr::null_mut();
            
            if cudaMalloc(&mut d_data, data_size) != CUDA_SUCCESS {
                return Err(ZkTurboError::GpuError("Failed to allocate NTT memory".to_string()));
            }
            
            // Copy data to device
            if cudaMemcpy(d_data, data.as_ptr() as *const c_void,
                         data_size, CUDA_MEMCPY_HOST_TO_DEVICE) != CUDA_SUCCESS {
                cudaFree(d_data);
                return Err(ZkTurboError::GpuError("Failed to copy NTT data to device".to_string()));
            }
            
            // TODO: Launch actual NTT kernel here
            // For now, we'll simulate
            cudaDeviceSynchronize();
            
            // Allocate result buffer
            let mut result = vec![0u8; data_size];
            
            // Copy result back
            if cudaMemcpy(result.as_mut_ptr() as *mut c_void, d_data,
                         data_size, CUDA_MEMCPY_DEVICE_TO_HOST) != CUDA_SUCCESS {
                cudaFree(d_data);
                return Err(ZkTurboError::GpuError("Failed to copy NTT result from device".to_string()));
            }
            
            // Free device memory
            cudaFree(d_data);
            
            tracing::debug!("NTT {} completed on GPU", if inverse { "inverse" } else { "forward" });
            
            Ok(result)
        }
    }
    
    fn get_device_info(&self) -> DeviceInfo {
        self.device_info.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    #[ignore] // Requires CUDA runtime
    fn test_cuda_initialization() {
        let backend = CudaBackend::initialize(None);
        assert!(backend.is_ok());
        
        let backend = backend.unwrap();
        let info = backend.get_device_info();
        assert!(!info.name.is_empty());
        assert!(info.memory > 0);
    }
}