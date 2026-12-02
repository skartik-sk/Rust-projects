#[allow(unused_imports)]
use crate::{ExecutionResult, Import, Instruction, MockModule, Runtime, SandboxError};
#[allow(unused_imports)]
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxConfig {
    pub gas_limit: u64,
    pub memory_limit_bytes: u64,
    pub allowed_imports: BTreeSet<Import>,
}
impl SandboxConfig {
    pub fn allow_import(mut self, import: Import) -> Self {
        self.allowed_imports.insert(import);
        self
    }
}
impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            gas_limit: 1_000_000,
            memory_limit_bytes: 64 * 1024 * 1024,
            allowed_imports: BTreeSet::new(),
        }
    }
}
