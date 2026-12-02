#[allow(unused_imports)]
use crate::{
    AggregatedProof, AggregationError, CpuBackend, DeviceAvailability, DigestState, Proof,
    ProofBackend, StaticDeviceAvailability,
};

pub struct ProofAggregator<B, A = StaticDeviceAvailability> {
    backend: B,
    availability: A,
}
impl<B> ProofAggregator<B, StaticDeviceAvailability> {
    pub fn new(backend: B) -> Self {
        Self {
            backend,
            availability: StaticDeviceAvailability::unavailable("no accelerator configured"),
        }
    }
}
impl<B, A> ProofAggregator<B, A>
where
    B: ProofBackend,
    A: DeviceAvailability,
{
    pub fn with_availability(backend: B, availability: A) -> Self {
        Self {
            backend,
            availability,
        }
    }

    pub fn aggregate(&self, proofs: &[Proof]) -> Result<AggregatedProof, AggregationError> {
        validate_batch(proofs)?;
        self.backend.aggregate_validated(proofs)
    }

    pub fn device_available(&self) -> bool {
        self.availability.is_available()
    }
}
pub fn validate_batch(proofs: &[Proof]) -> Result<(), AggregationError> {
    let Some(first) = proofs.first() else {
        return Err(AggregationError::EmptyBatch);
    };

    for (index, proof) in proofs.iter().enumerate() {
        if proof.circuit_id.trim().is_empty()
            || proof.bytes.is_empty()
            || proof.public_inputs.is_empty()
        {
            return Err(AggregationError::InvalidProof { index });
        }

        if proof.circuit_id != first.circuit_id {
            return Err(AggregationError::MixedCircuit {
                expected: first.circuit_id.clone(),
                found: proof.circuit_id.clone(),
                index,
            });
        }
    }

    Ok(())
}
