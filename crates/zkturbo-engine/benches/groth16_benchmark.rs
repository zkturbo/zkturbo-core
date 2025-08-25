use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use zkturbo_engine::groth16::Groth16Engine;
use zkturbo_engine::{ZkTurboEngine, EngineConfig};
use ark_bls12_381::{Bls12_381, Fr};
use ark_ff::Field;
use ark_relations::r1cs::{ConstraintSynthesizer, ConstraintSystemRef, SynthesisError};
use ark_relations::lc;
use ark_std::rand::thread_rng;
use ark_snark::{CircuitSpecificSetupSNARK, SNARK};
use std::time::Duration;

#[derive(Clone)]
struct BenchCircuit<F: Field> {
    num_constraints: usize,
    a: Option<F>,
    b: Option<F>,
}

impl<F: Field> ConstraintSynthesizer<F> for BenchCircuit<F> {
    fn generate_constraints(self, cs: ConstraintSystemRef<F>) -> Result<(), SynthesisError> {
        let a = cs.new_witness_variable(|| self.a.ok_or(SynthesisError::AssignmentMissing))?;
        let b = cs.new_witness_variable(|| self.b.ok_or(SynthesisError::AssignmentMissing))?;
        let mut prev = a;
        
        for _ in 0..self.num_constraints {
            let c = cs.new_witness_variable(|| {
                let a = self.a.ok_or(SynthesisError::AssignmentMissing)?;
                let b = self.b.ok_or(SynthesisError::AssignmentMissing)?;
                Ok(a * b)
            })?;
            
            cs.enforce_constraint(
                lc!() + prev,
                lc!() + b,
                lc!() + c
            )?;
            prev = c;
        }
        
        Ok(())
    }
}

fn bench_groth16_cpu(c: &mut Criterion) {
    let mut group = c.benchmark_group("groth16_cpu");
    group.measurement_time(Duration::from_secs(10));
    
    for num_constraints in [1000, 10000, 100000].iter() {
        let mut rng = thread_rng();
        
        // Setup
        let circuit = BenchCircuit::<Fr> {
            num_constraints: *num_constraints,
            a: None,
            b: None,
        };
        
        let (pk, vk) = Groth16Engine::<Bls12_381>::setup(circuit.clone(), &mut rng).unwrap();
        
        // Benchmark proving
        group.bench_with_input(
            BenchmarkId::from_parameter(num_constraints),
            num_constraints,
            |b, &num_constraints| {
                b.iter(|| {
                    let circuit = BenchCircuit {
                        num_constraints,
                        a: Some(Fr::from(2u64)),
                        b: Some(Fr::from(3u64)),
                    };
                    
                    let proof = Groth16Engine::<Bls12_381>::prove(
                        &pk,
                        circuit,
                        &mut thread_rng()
                    ).unwrap();
                    
                    black_box(proof)
                });
            },
        );
    }
    
    group.finish();
}

#[cfg(feature = "cuda")]
fn bench_groth16_gpu(c: &mut Criterion) {
    let mut group = c.benchmark_group("groth16_gpu");
    group.measurement_time(Duration::from_secs(10));
    
    // Initialize GPU engine
    let config = EngineConfig {
        use_gpu: true,
        gpu_device_id: Some(0),
        ..Default::default()
    };
    let _engine = ZkTurboEngine::new(config);
    
    for num_constraints in [1000, 10000, 100000, 1000000].iter() {
        let mut rng = thread_rng();
        
        // Setup
        let circuit = BenchCircuit::<Fr> {
            num_constraints: *num_constraints,
            a: None,
            b: None,
        };
        
        let (pk, vk) = Groth16Engine::<Bls12_381>::setup(circuit.clone(), &mut rng).unwrap();
        
        // Benchmark GPU proving
        group.bench_with_input(
            BenchmarkId::from_parameter(num_constraints),
            num_constraints,
            |b, &num_constraints| {
                b.iter(|| {
                    let circuit = BenchCircuit {
                        num_constraints,
                        a: Some(Fr::from(2u64)),
                        b: Some(Fr::from(3u64)),
                    };
                    
                    // GPU acceleration happens internally
                    let proof = Groth16Engine::<Bls12_381>::prove(
                        &pk,
                        circuit,
                        &mut thread_rng()
                    ).unwrap();
                    
                    black_box(proof)
                });
            },
        );
    }
    
    group.finish();
}

fn bench_verification(c: &mut Criterion) {
    let mut group = c.benchmark_group("verification");
    let mut rng = thread_rng();
    
    let circuit = BenchCircuit::<Fr> {
        num_constraints: 10000,
        a: None,
        b: None,
    };
    
    let (pk, vk) = Groth16Engine::<Bls12_381>::setup(circuit.clone(), &mut rng).unwrap();
    
    let circuit = BenchCircuit {
        num_constraints: 10000,
        a: Some(Fr::from(2u64)),
        b: Some(Fr::from(3u64)),
    };
    
    let proof = Groth16Engine::<Bls12_381>::prove(&pk, circuit, &mut rng).unwrap();
    let public_inputs = vec![];
    
    group.bench_function("verify", |b| {
        b.iter(|| {
            let valid = Groth16Engine::<Bls12_381>::verify(
                &vk,
                &public_inputs,
                &proof
            ).unwrap();
            black_box(valid)
        });
    });
    
    group.finish();
}

#[cfg(not(feature = "cuda"))]
criterion_group!(benches, bench_groth16_cpu, bench_verification);

#[cfg(feature = "cuda")]
criterion_group!(benches, bench_groth16_cpu, bench_groth16_gpu, bench_verification);

criterion_main!(benches);