use ark_bls12_381::{Bls12_381, Fr};
use ark_std::rand::thread_rng;
use zkturbo_engine::circuits::age_verification::AgeVerificationCircuit;
use zkturbo_engine::groth16::Groth16Engine;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🔐 ZK Turbo - Age Verification Example");
    println!("======================================\n");
    println!("Proving age >= 18 without revealing exact age\n");
    
    let mut rng = thread_rng();
    
    println!("1️⃣  Setting up circuit parameters...");
    let empty_circuit = AgeVerificationCircuit::<Fr> {
        birth_year: None,
        current_year: None,
        min_age: None,
    };
    let (pk, vk) = Groth16Engine::<Bls12_381>::setup(empty_circuit, &mut rng)?;
    println!("   ✅ Setup complete\n");
    
    println!("2️⃣  Creating private witness...");
    let birth_year = Fr::from(1995u64);
    let current_year = Fr::from(2025u64);
    let min_age = Fr::from(18u64);
    
    println!("   Private: Birth year = 1995");
    println!("   Public: Current year = 2025");
    println!("   Public: Minimum age = 18");
    println!("   Actual age: 30 years\n");
    
    println!("3️⃣  Generating zero-knowledge proof...");
    let circuit = AgeVerificationCircuit {
        birth_year: Some(birth_year),
        current_year: Some(current_year),
        min_age: Some(min_age),
    };
    let proof = Groth16Engine::<Bls12_381>::prove(&pk, circuit, &mut rng)?;
    println!("   ✅ Proof generated\n");
    
    println!("4️⃣  Verifying proof (verifier only knows current year and min age)...");
    let public_inputs = vec![current_year, min_age];
    let valid = Groth16Engine::<Bls12_381>::verify(&vk, &public_inputs, &proof)?;
    
    if valid {
        println!("   ✅ Age verification PASSED!");
        println!("\n🎉 The prover is at least 18 years old (without revealing exact age)");
    } else {
        println!("   ❌ Age verification FAILED!");
    }
    
    println!("\n📝 Note: The verifier learned that the person is >= 18,");
    println!("   but NOT their exact birth year or age!");
    
    Ok(())
}