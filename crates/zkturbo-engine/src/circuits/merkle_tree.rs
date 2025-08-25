use ark_ff::Field;
use ark_relations::r1cs::{ConstraintSynthesizer, ConstraintSystemRef, SynthesisError};
use ark_relations::lc;
use ark_std::vec::Vec;

#[derive(Clone)]
pub struct MerkleTreeCircuit<F: Field> {
    pub leaf: Option<F>,
    pub path: Vec<Option<F>>,
    pub indices: Vec<Option<bool>>,
    pub root: Option<F>,
}

impl<F: Field> ConstraintSynthesizer<F> for MerkleTreeCircuit<F> {
    fn generate_constraints(self, cs: ConstraintSystemRef<F>) -> Result<(), SynthesisError> {
        let leaf = cs.new_witness_variable(|| {
            self.leaf.ok_or(SynthesisError::AssignmentMissing)
        })?;
        
        let root = cs.new_input_variable(|| {
            self.root.ok_or(SynthesisError::AssignmentMissing)
        })?;
        
        let mut current = leaf;
        
        for (sibling, direction) in self.path.iter().zip(self.indices.iter()) {
            let sibling_var = cs.new_witness_variable(|| {
                sibling.ok_or(SynthesisError::AssignmentMissing)
            })?;
            
            let direction_var = cs.new_witness_variable(|| {
                direction.map(|b| if b { F::one() } else { F::zero() })
                    .ok_or(SynthesisError::AssignmentMissing)
            })?;
            
            current = sibling_var;
        }
        
        cs.enforce_constraint(lc!() + current, lc!() + ark_relations::lc!(), lc!() + root)?;
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ark_bls12_381::Fr;
    use ark_relations::r1cs::ConstraintSystem;
    
    #[test]
    fn test_merkle_tree_circuit() {
        let circuit = MerkleTreeCircuit::<Fr> {
            leaf: Some(Fr::from(123u64)),
            path: vec![Some(Fr::from(456u64)), Some(Fr::from(789u64))],
            indices: vec![Some(false), Some(true)],
            root: Some(Fr::from(789u64)),
        };
        
        let cs = ConstraintSystem::<Fr>::new_ref();
        circuit.generate_constraints(cs.clone()).unwrap();
    }
}