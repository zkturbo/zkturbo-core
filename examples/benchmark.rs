use zkturbo_engine::groth16::Groth16Engine;
use ark_bls12_381::{Bls12_381, Fr};
use ark_ff::Field;
use ark_relations::r1cs::{ConstraintSynthesizer, ConstraintSystemRef, SynthesisError};
use ark_relations::lc;
use ark_std::rand::thread_rng;
use std::time::Instant;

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

fn main() {
    println!("🚀 ZK Turbo Engine - Performance Benchmark");
    println!("==========================================\n");
    
    #[cfg(feature = "cuda")]
    {
        println!("✅ GPU acceleration: ENABLED (CUDA)");
        // Initialize GPU
        use zkturbo_engine::{ZkTurboEngine, EngineConfig};
        let config = EngineConfig {
            use_gpu: true,
            gpu_device_id: Some(0),
            ..Default::default()
        };
        let _engine = ZkTurboEngine::new(config);
    }
    
    #[cfg(not(feature = "cuda"))]
    println!("❌ GPU acceleration: DISABLED");
    
    println!("\nRunning benchmarks...\n");
    
    let constraint_sizes = vec![100, 1000, 10000];
    let mut rng = thread_rng();
    
    for &num_constraints in &constraint_sizes {
        println!("📊 Testing with {} constraints:", num_constraints);
        
        // Setup
        let setup_circuit = BenchCircuit::<Fr> {
            num_constraints,
            a: None,
            b: None,
        };
        
        let start = Instant::now();
        let (pk, _vk) = Groth16Engine::<Bls12_381>::setup(setup_circuit, &mut rng).unwrap();
        let setup_time = start.elapsed();
        println!("  ⏱️  Setup time: {:?}", setup_time);
        
        // Proving
        let prove_circuit = BenchCircuit {
            num_constraints,
            a: Some(Fr::from(2u64)),
            b: Some(Fr::from(3u64)),
        };
        
        let start = Instant::now();
        let _proof = Groth16Engine::<Bls12_381>::prove(&pk, prove_circuit, &mut rng).unwrap();
        let prove_time = start.elapsed();
        println!("  ⏱️  Prove time: {:?}", prove_time);
        println!("  ⚡ Constraints/sec: {:.0}", num_constraints as f64 / prove_time.as_secs_f64());
        println!();
    }
    
    println!("✅ Benchmark complete!");
}