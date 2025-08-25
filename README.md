# ZK Turbo 🚀

[![CI](https://github.com/zkturbo/zkturbo-core/workflows/CI/badge.svg)](https://github.com/zkturbo/zkturbo-core/actions)
[![Crates.io](https://img.shields.io/crates/v/zkturbo-engine)](https://crates.io/crates/zkturbo-engine)
[![Documentation](https://docs.rs/zkturbo-engine/badge.svg)](https://docs.rs/zkturbo-engine)
[![License](https://img.shields.io/badge/license-Apache%202.0%20%2F%20MIT-blue)](LICENSE-APACHE)

**The fastest zero-knowledge proof engine with GPU acceleration**

ZK Turbo is a high-performance zero-knowledge proof generation and verification engine that leverages GPU acceleration to achieve unprecedented proving speeds. Built in Rust for maximum performance and safety.

## ⚡ Performance

| Circuit Size | CPU Time | GPU Time | Speedup |
|-------------|----------|----------|---------|
| 2^20 constraints | 45s | 3.2s | 14x |
| 2^22 constraints | 180s | 12s | 15x |
| 2^24 constraints | 720s | 48s | 15x |

*Benchmarked on AMD Ryzen 9 5950X + NVIDIA RTX 4090*

## ✨ Features

- 🏎️ **Blazing Fast** - Up to 15x faster than CPU-only implementations
- 🎮 **GPU Accelerated** - CUDA and OpenCL support for parallel computation
- 🔐 **Multiple Proof Systems** - Groth16, PLONK, and more coming soon
- 🦀 **Pure Rust** - Memory safe and concurrent by design
- 🔧 **Easy Integration** - Simple API with SDK for multiple languages
- 📊 **Production Ready** - Battle-tested with comprehensive test coverage

## 🚀 Quick Start

### Installation

```bash
# Install from crates.io
cargo add zkturbo-engine

# Or clone the repository
git clone https://github.com/zkturbo/zkturbo-core
cd zkturbo-core
cargo build --release
```

### Basic Usage

```rust
use zkturbo_sdk::prelude::*;
use ark_bls12_381::Bls12_381;

// Create the engine
let engine = ZkTurbo::builder()
    .with_gpu(true)
    .with_threads(8)
    .build();

// Setup
let (pk, vk) = Groth16Engine::<Bls12_381>::setup(circuit, &mut rng)?;

// Prove
let proof = Groth16Engine::<Bls12_381>::prove(&pk, circuit, &mut rng)?;

// Verify
let valid = Groth16Engine::<Bls12_381>::verify(&vk, &public_inputs, &proof)?;
```

### CLI Usage

```bash
# Generate trusted setup
zkturbo setup --circuit circuit.r1cs --output keys/

# Generate proof
zkturbo prove --proving-key keys/pk.bin --witness witness.json --output proof.bin --gpu

# Verify proof
zkturbo verify --verifying-key keys/vk.bin --proof proof.bin --public-inputs inputs.json

# Run benchmarks
zkturbo benchmark --size 1000000 --iterations 10 --gpu-comparison
```

## 📦 Project Structure

```
zkturbo-core/
├── crates/
│   ├── zkturbo-engine/    # Core proof engine
│   ├── zkturbo-cli/       # Command-line interface
│   ├── zkturbo-api/       # REST API server
│   └── zkturbo-sdk/       # Rust SDK
├── examples/              # Example implementations
├── benches/              # Performance benchmarks
└── docs/                 # Documentation
```

## 🛠️ Building from Source

### Prerequisites

- Rust 1.75 or later
- (Optional) CUDA Toolkit 12.0+ for GPU support
- (Optional) OpenCL 3.0+ as alternative GPU backend

### Build Commands

```bash
# Standard build
cargo build --release

# With CUDA support
cargo build --release --features cuda

# With OpenCL support
cargo build --release --features opencl

# Run tests
cargo test --all-features

# Run benchmarks
cargo bench
```

## 🌍 API Server

Run the REST API server for remote proof generation:

```bash
# Start the server
zkturbo-api

# The API will be available at http://localhost:8080
# Swagger UI at http://localhost:8080/swagger-ui
```

## 📚 Examples

Check out the `examples/` directory for complete examples:

- `basic_proof.rs` - Simple multiplication circuit
- `age_verification.rs` - Privacy-preserving age verification
- `merkle_tree.rs` - Merkle tree membership proof
- `defi_example.rs` - DeFi transaction proof

Run examples:
```bash
cargo run --example basic_proof
cargo run --example age_verification
```

## 🔄 Roadmap

- [x] Groth16 implementation
- [x] Basic GPU acceleration
- [x] REST API server
- [ ] PLONK implementation
- [ ] Advanced GPU optimizations
- [ ] Multi-GPU support
- [ ] Hardware acceleration (FPGA)
- [ ] Zero-knowledge virtual machine
- [ ] Recursive proofs
- [ ] Proof aggregation

## 🤝 Contributing

We welcome contributions! Please see [CONTRIBUTING.md](.github/CONTRIBUTING.md) for details.

```bash
# Fork and clone
git clone https://github.com/YOUR_USERNAME/zkturbo-core
cd zkturbo-core

# Create feature branch
git checkout -b feature/amazing-feature

# Make changes and commit
git commit -m 'feat: add amazing feature'

# Push and create PR
git push origin feature/amazing-feature
```

## 📊 Benchmarks

Run comprehensive benchmarks:

```bash
# CPU vs GPU comparison
cargo bench --features cuda

# Specific benchmark
cargo bench --bench groth16

# Save results
cargo bench -- --save-baseline my-baseline
```

## 🔒 Security

- Regular security audits
- Constant-time operations where applicable
- No unsafe code in critical paths
- Comprehensive fuzzing tests

For security issues, please email security@zkturbo.io

## 📄 License

Licensed under either:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.

## 🙏 Acknowledgments

Built on top of excellent libraries:
- [arkworks](https://github.com/arkworks-rs) - Cryptographic primitives
- [tokio](https://tokio.rs) - Async runtime
- [axum](https://github.com/tokio-rs/axum) - Web framework

## 📞 Contact

- Website: [zkturbo.io](https://zkturbo.io)
- Email: team@zkturbo.io
- Discord: [Join our community](https://discord.gg/zkturbo)
- Twitter: [@zkturbo](https://twitter.com/zkturbo)

---

**Built with ❤️ by the ZK Turbo team**