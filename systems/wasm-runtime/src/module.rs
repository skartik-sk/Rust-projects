#[allow(unused_imports)]
use crate::{ExecutionResult, Import, Instruction, Runtime, SandboxConfig, SandboxError};
#[allow(unused_imports)]
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MockModule {
    pub(crate) instructions: Vec<Instruction>,
    pub(crate) imports: Vec<Import>,
}
impl MockModule {
    pub fn new(instructions: Vec<Instruction>) -> Self {
        Self {
            instructions,
            imports: Vec::new(),
        }
    }

    pub fn with_import(mut self, import: Import) -> Self {
        self.imports.push(import);
        self
    }
}
