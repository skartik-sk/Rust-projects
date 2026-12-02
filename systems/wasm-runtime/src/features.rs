#[allow(unused_imports)]
use crate::{
    ExecutionResult, Import, Instruction, MockModule, Runtime, SandboxConfig, SandboxError,
};
#[allow(unused_imports)]
use std::collections::BTreeSet;

#[cfg(feature = "wasmtime")]
pub mod wasmtime_backend {
    /// The crate keeps Wasmtime behind this feature boundary. The default build
    /// remains a deterministic mock sandbox with no heavyweight runtime dependency.
    pub fn available() -> bool {
        false
    }
}
