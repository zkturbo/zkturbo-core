use ark_ec::pairing::Pairing;
use ark_groth16::{Groth16, PreparedVerifyingKey, Proof, ProvingKey, VerifyingKey};
use ark_relations::r1cs::{ConstraintSynthesizer, ConstraintSystem};
use ark_serialize::{CanonicalDeserialize, CanonicalSerialize};
use ark_std::rand::{CryptoRng, RngCore};
use ark_snark::{CircuitSpecificSetupSNARK, SNARK};

use crate::{Result, ZkTurboError};

pub struct Groth16Engine<E: Pairing> {
    _phantom: std::marker::PhantomData<E>,
}

impl<E: Pairing> Groth16Engine<E> {
    pub fn setup<C: ConstraintSynthesizer<E::ScalarField>, R: RngCore + CryptoRng>(
        circuit: C,
        rng: &mut R,
    ) -> Result<(ProvingKey<E>, VerifyingKey<E>)> {
        Groth16::<E>::setup(circuit, rng)
            .map_err(|e| ZkTurboError::SetupError(e.to_string()))
    }
    
    pub fn prove<C: ConstraintSynthesizer<E::ScalarField>, R: RngCore + CryptoRng>(
        proving_key: &ProvingKey<E>,
        circuit: C,
        rng: &mut R,
    ) -> Result<Proof<E>> {
        #[cfg(feature = "parallel")]
        {
            tracing::info!("Using parallel proving with rayon");
        }
        
        Groth16::<E>::prove(proving_key, circuit, rng)
            .map_err(|e| ZkTurboError::SynthesisError(e.to_string()))
    }
    
    pub fn verify(
        verifying_key: &VerifyingKey<E>,
        public_inputs: &[E::ScalarField],
        proof: &Proof<E>,
    ) -> Result<bool> {
        let pvk = PreparedVerifyingKey::from(verifying_key.clone());
        
        Groth16::<E>::verify_with_processed_vk(&pvk, public_inputs, proof)
            .map_err(|e| ZkTurboError::VerificationError(e.to_string()))
    }
    
    pub fn verify_prepared(
        prepared_vk: &PreparedVerifyingKey<E>,
        public_inputs: &[E::ScalarField],
        proof: &Proof<E>,
    ) -> Result<bool> {
        Groth16::<E>::verify_with_processed_vk(prepared_vk, public_inputs, proof)
            .map_err(|e| ZkTurboError::VerificationError(e.to_string()))
    }
}

pub fn serialize_proof<E: Pairing>(proof: &Proof<E>) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    proof.serialize_compressed(&mut bytes)
        .map_err(|e| ZkTurboError::SerializationError(e.to_string()))?;
    Ok(bytes)
}

pub fn deserialize_proof<E: Pairing>(bytes: &[u8]) -> Result<Proof<E>> {
    Proof::<E>::deserialize_compressed(bytes)
        .map_err(|e| ZkTurboError::SerializationError(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ark_bls12_381::Bls12_381;
    use ark_relations::r1cs::{ConstraintSynthesizer, ConstraintSystemRef, SynthesisError};
    use ark_std::rand::thread_rng;
    use ark_ff::Field;
    
    #[derive(Clone)]
    struct DummyCircuit<F: Field> {
        a: Option<F>,
        b: Option<F>,
    }
    
    impl<F: Field> ConstraintSynthesizer<F> for DummyCircuit<F> {
        fn generate_constraints(self, cs: ConstraintSystemRef<F>) -> Result<(), SynthesisError> {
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
    
    #[test]
    fn test_groth16_prove_verify() {
        type E = Bls12_381;
        let mut rng = thread_rng();
        
        let circuit = DummyCircuit {
            a: None,
            b: None,
        };
        
        let (pk, vk) = Groth16Engine::<E>::setup(circuit.clone(), &mut rng).unwrap();
        
        let circuit = DummyCircuit {
            a: Some(<E as Pairing>::ScalarField::from(2u64)),
            b: Some(<E as Pairing>::ScalarField::from(3u64)),
        };
        
        let proof = Groth16Engine::<E>::prove(&pk, circuit, &mut rng).unwrap();
        
        let public_input = vec![<E as Pairing>::ScalarField::from(6u64)];
        let valid = Groth16Engine::<E>::verify(&vk, &public_input, &proof).unwrap();
        assert!(valid);
    }
}