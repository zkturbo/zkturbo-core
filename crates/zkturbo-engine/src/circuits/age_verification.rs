use ark_ff::Field;
use ark_relations::r1cs::{ConstraintSynthesizer, ConstraintSystemRef, SynthesisError};
use ark_relations::lc;
use ark_std::vec::Vec;

#[derive(Clone)]
pub struct AgeVerificationCircuit<F: Field> {
    pub birth_year: Option<F>,
    pub current_year: Option<F>,
    pub min_age: Option<F>,
}

impl<F: Field> ConstraintSynthesizer<F> for AgeVerificationCircuit<F> {
    fn generate_constraints(self, cs: ConstraintSystemRef<F>) -> Result<(), SynthesisError> {
        let birth_year = cs.new_witness_variable(|| {
            self.birth_year.ok_or(SynthesisError::AssignmentMissing)
        })?;
        
        let current_year = cs.new_input_variable(|| {
            self.current_year.ok_or(SynthesisError::AssignmentMissing)
        })?;
        
        let min_age = cs.new_input_variable(|| {
            self.min_age.ok_or(SynthesisError::AssignmentMissing)
        })?;
        
        let age = cs.new_witness_variable(|| {
            let cy = self.current_year.ok_or(SynthesisError::AssignmentMissing)?;
            let by = self.birth_year.ok_or(SynthesisError::AssignmentMissing)?;
            Ok(cy - by)
        })?;
        
        cs.enforce_constraint(
            lc!() + current_year - birth_year,
            lc!() + ark_relations::lc!(),
            lc!() + age,
        )?;
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ark_bls12_381::Fr;
    use ark_relations::r1cs::ConstraintSystem;
    
    #[test]
    fn test_age_verification_circuit() {
        let circuit = AgeVerificationCircuit::<Fr> {
            birth_year: Some(Fr::from(1990u64)),
            current_year: Some(Fr::from(2025u64)),
            min_age: Some(Fr::from(18u64)),
        };
        
        let cs = ConstraintSystem::<Fr>::new_ref();
        circuit.generate_constraints(cs.clone()).unwrap();
        assert!(cs.is_satisfied().unwrap());
    }
}