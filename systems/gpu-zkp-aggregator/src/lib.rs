mod aggregator;
mod backend;
mod digest;
mod types;

pub use aggregator::{ProofAggregator, validate_batch};
#[cfg(feature = "gpu")]
pub use backend::AcceleratorBackend;
pub use backend::{CpuBackend, DeviceAvailability, ProofBackend, StaticDeviceAvailability};
pub(crate) use digest::DigestState;
pub use types::{AggregatedProof, AggregationError, Proof};

#[cfg(test)]
mod tests;
