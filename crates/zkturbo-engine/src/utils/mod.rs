use ark_ff::Field;
use ark_serialize::{CanonicalDeserialize, CanonicalSerialize};
use std::io::{Read, Write};

use crate::Result;

pub fn serialize_field_elements<F: Field + CanonicalSerialize>(
    elements: &[F],
) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    for element in elements {
        element.serialize_compressed(&mut bytes)
            .map_err(|e| crate::ZkTurboError::SerializationError(e.to_string()))?;
    }
    Ok(bytes)
}

pub fn deserialize_field_elements<F: Field + CanonicalDeserialize>(
    bytes: &[u8],
    count: usize,
) -> Result<Vec<F>> {
    let mut cursor = std::io::Cursor::new(bytes);
    let mut elements = Vec::with_capacity(count);
    
    for _ in 0..count {
        let element = F::deserialize_compressed(&mut cursor)
            .map_err(|e| crate::ZkTurboError::SerializationError(e.to_string()))?;
        elements.push(element);
    }
    
    Ok(elements)
}

pub fn compute_domain_size(num_constraints: usize) -> usize {
    let size = num_constraints.next_power_of_two();
    std::cmp::max(size, 2)
}

#[cfg(feature = "parallel")]
pub fn parallel_compute<T, F>(data: &[T], f: F) -> Vec<T::Output>
where
    T: Send + Sync,
    F: Fn(&T) -> T::Output + Send + Sync,
    T::Output: Send,
{
    use rayon::prelude::*;
    data.par_iter().map(f).collect()
}

#[cfg(not(feature = "parallel"))]
pub fn parallel_compute<T, F, O>(data: &[T], f: F) -> Vec<O>
where
    F: Fn(&T) -> O,
{
    data.iter().map(f).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ark_bls12_381::Fr;
    
    #[test]
    fn test_field_serialization() {
        let elements = vec![Fr::from(1u64), Fr::from(2u64), Fr::from(3u64)];
        let bytes = serialize_field_elements(&elements).unwrap();
        let deserialized = deserialize_field_elements::<Fr>(&bytes, 3).unwrap();
        assert_eq!(elements, deserialized);
    }
    
    #[test]
    fn test_domain_size() {
        assert_eq!(compute_domain_size(0), 2);
        assert_eq!(compute_domain_size(1), 2);
        assert_eq!(compute_domain_size(3), 4);
        assert_eq!(compute_domain_size(5), 8);
        assert_eq!(compute_domain_size(100), 128);
    }
}