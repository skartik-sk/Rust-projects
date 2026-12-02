#[allow(unused_imports)]
use crate::{
    CpuBackend, DeviceAvailability, DigestState, ProofAggregator, ProofBackend,
    StaticDeviceAvailability, validate_batch,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proof {
    pub circuit_id: String,
    pub bytes: Vec<u8>,
    pub public_inputs: Vec<u8>,
}
impl Proof {
    pub fn new(
        circuit_id: impl Into<String>,
        bytes: impl Into<Vec<u8>>,
        public_inputs: impl Into<Vec<u8>>,
    ) -> Self {
        Self {
            circuit_id: circuit_id.into(),
            bytes: bytes.into(),
            public_inputs: public_inputs.into(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AggregatedProof {
    pub backend: &'static str,
    pub proof_count: usize,
    pub circuit_id: String,
    pub digest: [u8; 32],
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AggregationError {
    EmptyBatch,
    InvalidProof {
        index: usize,
    },
    MixedCircuit {
        expected: String,
        found: String,
        index: usize,
    },
    BackendUnavailable(&'static str),
}
