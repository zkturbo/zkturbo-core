use ark_bls12_381::{Bls12_381, Fr};
use ark_ff::Field;
use ark_relations::r1cs::{ConstraintSynthesizer, ConstraintSystemRef, SynthesisError};
use ark_std::rand::thread_rng;
use zkturbo_engine::groth16::Groth16Engine;

#[derive(Clone)]
struct MultiplicationCircuit {
    a: Option<Fr>,
    b: Option<Fr>,
}

impl ConstraintSynthesizer<Fr> for MultiplicationCircuit {
    fn generate_constraints(self, cs: ConstraintSystemRef<Fr>) -> Result<(), SynthesisError> {
        let a = cs.new_witness_variable(|| self.a.ok_or(SynthesisError::AssignmentMissing))?;
        let b = cs.new_witness_variable(|| self.b.ok_or(SynthesisError::AssignmentMissing))?;
        let c = cs.new_input_variable(|| {
            let a = self.a.ok_or(SynthesisError::AssignmentMissing)?;
            let b = self.b.ok_or(SynthesisError::AssignmentMissing)?;
            Ok(a * b)
        })?;
        
        cs.enforce_constraint(lc!() + a, lc!() + b, lc!() + c)?;
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🔧 ZK Turbo - Basic Proof Example");
    println!("==================================\n");
    
    let mut rng = thread_rng();
    
    println!("1️⃣  Setting up trusted parameters...");
    let circuit = MultiplicationCircuit { a: None, b: None };
    let (pk, vk) = Groth16Engine::<Bls12_381>::setup(circuit, &mut rng)?;
    println!("   ✅ Setup complete\n");
    
    println!("2️⃣  Creating witness values...");
    let a = Fr::from(3u64);
    let b = Fr::from(7u64);
    let c = a * b;
    println!("   a = 3");
    println!("   b = 7");
    println!("   c = a * b = 21\n");
    
    println!("3️⃣  Generating proof...");
    let circuit = MultiplicationCircuit {
        a: Some(a),
        b: Some(b),
    };
    let proof = Groth16Engine::<Bls12_381>::prove(&pk, circuit, &mut rng)?;
    println!("   ✅ Proof generated\n");
    
    println!("4️⃣  Verifying proof...");
    let public_inputs = vec![c];
    let valid = Groth16Engine::<Bls12_381>::verify(&vk, &public_inputs, &proof)?;
    
    if valid {
        println!("   ✅ Proof is VALID!");
        println!("\n🎉 Success! The prover knows a and b such that a * b = 21");
    } else {
        println!("   ❌ Proof is INVALID!");
    }
    
    Ok(())
}