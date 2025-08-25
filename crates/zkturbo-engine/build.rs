use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    // Only build CUDA kernels if cuda feature is enabled
    if env::var("CARGO_FEATURE_CUDA").is_ok() {
        println!("cargo:rerun-if-changed=cuda/msm_kernel.cu");
        println!("cargo:rerun-if-changed=cuda/ntt_kernel.cu");
        
        let cuda_path = env::var("CUDA_HOME")
            .or_else(|_| env::var("CUDA_PATH"))
            .unwrap_or_else(|_| "/usr/local/cuda".to_string());
        
        let out_dir = env::var("OUT_DIR").unwrap();
        let out_path = PathBuf::from(&out_dir);
        
        // Compile MSM kernel
        let msm_output = Command::new("nvcc")
            .args(&[
                "-c",
                "cuda/msm_kernel.cu",
                "-o",
                &out_path.join("msm_kernel.o").to_str().unwrap(),
                "-arch=sm_75", // For RTX 3070 (compute capability 8.6, but we'll use 7.5 for compatibility)
                "-O3",
                "--use_fast_math",
                "-Xcompiler", "-fPIC",
            ])
            .output()
            .expect("Failed to compile MSM kernel");
        
        if !msm_output.status.success() {
            panic!("CUDA compilation failed:\n{}", 
                   String::from_utf8_lossy(&msm_output.stderr));
        }
        
        // Compile NTT kernel
        let ntt_output = Command::new("nvcc")
            .args(&[
                "-c",
                "cuda/ntt_kernel.cu",
                "-o",
                &out_path.join("ntt_kernel.o").to_str().unwrap(),
                "-arch=sm_75",
                "-O3",
                "--use_fast_math",
                "-Xcompiler", "-fPIC",
            ])
            .output()
            .expect("Failed to compile NTT kernel");
        
        if !ntt_output.status.success() {
            panic!("CUDA compilation failed:\n{}", 
                   String::from_utf8_lossy(&ntt_output.stderr));
        }
        
        // Create static library
        Command::new("ar")
            .args(&[
                "rcs",
                &out_path.join("libzkturbo_cuda.a").to_str().unwrap(),
                &out_path.join("msm_kernel.o").to_str().unwrap(),
                &out_path.join("ntt_kernel.o").to_str().unwrap(),
            ])
            .output()
            .expect("Failed to create static library");
        
        // Link with CUDA libraries
        println!("cargo:rustc-link-search=native={}", out_dir);
        println!("cargo:rustc-link-search=native={}/lib64", cuda_path);
        println!("cargo:rustc-link-lib=static=zkturbo_cuda");
        println!("cargo:rustc-link-lib=cudart");
        println!("cargo:rustc-link-lib=cuda");
    }
}