#[allow(unused_imports)]
use crate::{
    AggregatedProof, AggregationError, DigestState, Proof, ProofAggregator, validate_batch,
};

pub trait ProofBackend {
    fn name(&self) -> &'static str;
    fn aggregate_validated(&self, proofs: &[Proof]) -> Result<AggregatedProof, AggregationError>;
}
pub trait DeviceAvailability {
    fn is_available(&self) -> bool;
    fn reason(&self) -> Option<&str>;
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaticDeviceAvailability {
    available: bool,
    reason: Option<String>,
}
impl StaticDeviceAvailability {
    pub fn available() -> Self {
        Self {
            available: true,
            reason: None,
        }
    }

    pub fn unavailable(reason: impl Into<String>) -> Self {
        Self {
            available: false,
            reason: Some(reason.into()),
        }
    }
}
impl DeviceAvailability for StaticDeviceAvailability {
    fn is_available(&self) -> bool {
        self.available
    }

    fn reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}
#[derive(Clone, Debug, Default)]
pub struct CpuBackend;
impl ProofBackend for CpuBackend {
    fn name(&self) -> &'static str {
        "cpu"
    }

    fn aggregate_validated(&self, proofs: &[Proof]) -> Result<AggregatedProof, AggregationError> {
        validate_batch(proofs)?;

        let mut state = DigestState::new();
        for proof in proofs {
            state.update(proof.circuit_id.as_bytes());
            state.update(&(proof.bytes.len() as u64).to_le_bytes());
            state.update(&proof.bytes);
            state.update(&(proof.public_inputs.len() as u64).to_le_bytes());
            state.update(&proof.public_inputs);
        }

        Ok(AggregatedProof {
            backend: self.name(),
            proof_count: proofs.len(),
            circuit_id: proofs[0].circuit_id.clone(),
            digest: state.finish(),
        })
    }
}
#[cfg(feature = "gpu")]
pub trait AcceleratorBackend: ProofBackend {
    fn warm_device(&mut self) -> Result<(), AggregationError>;
}
