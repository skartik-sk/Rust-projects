#[allow(unused_imports)]
use crate::{ExecutionResult, Import, Instruction, MockModule, Runtime, SandboxConfig};
#[allow(unused_imports)]
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SandboxError {
    ForbiddenImport { module: String, name: String },
    GasExhausted { limit: u64, used: u64 },
    MemoryLimitExceeded { limit: u64, requested: u64 },
    StackUnderflow,
    IntegerOverflow,
}
impl std::fmt::Display for SandboxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ForbiddenImport { module, name } => {
                write!(f, "forbidden import {module}.{name}")
            }
            Self::GasExhausted { limit, used } => {
                write!(f, "gas exhausted: limit {limit}, used {used}")
            }
            Self::MemoryLimitExceeded { limit, requested } => {
                write!(
                    f,
                    "memory limit exceeded: limit {limit}, requested {requested}"
                )
            }
            Self::StackUnderflow => f.write_str("mock execution stack underflow"),
            Self::IntegerOverflow => f.write_str("mock execution integer overflow"),
        }
    }
}
impl std::error::Error for SandboxError {}
