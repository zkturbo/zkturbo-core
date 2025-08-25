# zkturbo-engine

High-performance zero-knowledge proof engine with GPU acceleration.

## Features

- **Groth16** - Efficient zk-SNARK construction
- **PLONK** - Universal and updatable trusted setup
- **GPU Acceleration** - CUDA and OpenCL support for faster proving
- **Parallel Processing** - Multi-core CPU optimization with Rayon
- **Multiple Curves** - Support for BLS12-381, BN254, and more

## Usage

```rust
use zkturbo_engine::{ZkTurboEngine, EngineConfig};
use zkturbo_engine::groth16::Groth16Engine;
use ark_bls12_381::Bls12_381;

// Create engine with default config
let engine = ZkTurboEngine::with_default_config();

// Or with custom config
let config = EngineConfig {
    use_gpu: true,
    num_threads: Some(8),
    ..Default::default()
};
let engine = ZkTurboEngine::new(config);

// Setup and prove
let (pk, vk) = Groth16Engine::<Bls12_381>::setup(circuit, &mut rng)?;
let proof = Groth16Engine::<Bls12_381>::prove(&pk, circuit, &mut rng)?;
let valid = Groth16Engine::<Bls12_381>::verify(&vk, &public_inputs, &proof)?;
```

## Performance

See [benchmarks](../../benches/) for detailed performance comparisons.

## License

Licensed under either Apache 2.0 or MIT at your option.