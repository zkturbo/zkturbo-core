use ark_ff::Field;
use ark_relations::r1cs::{ConstraintSynthesizer, ConstraintSystemRef, SynthesisError};
use ark_relations::lc;

pub mod age_verification;
pub mod merkle_tree;

pub trait Circuit<F: Field>: ConstraintSynthesizer<F> + Clone {
    fn num_constraints(&self) -> usize;
    fn num_variables(&self) -> usize;
}

#[derive(Clone)]
pub struct ExampleCircuit<F: Field> {
    pub a: Option<F>,
    pub b: Option<F>,
    pub c: Option<F>,
}

impl<F: Field> ConstraintSynthesizer<F> for ExampleCircuit<F> {
    fn generate_constraints(self, cs: ConstraintSystemRef<F>) -> Result<(), SynthesisError> {
        let a = cs.new_witness_variable(|| self.a.ok_or(SynthesisError::AssignmentMissing))?;
        let b = cs.new_witness_variable(|| self.b.ok_or(SynthesisError::AssignmentMissing))?;
        let c = cs.new_input_variable(|| self.c.ok_or(SynthesisError::AssignmentMissing))?;
        
        cs.enforce_constraint(lc!() + a, lc!() + b, lc!() + c)?;
        
        Ok(())
    }
}

impl<F: Field> Circuit<F> for ExampleCircuit<F> {
    fn num_constraints(&self) -> usize {
        1
    }
    
    fn num_variables(&self) -> usize {
        3
    }
}