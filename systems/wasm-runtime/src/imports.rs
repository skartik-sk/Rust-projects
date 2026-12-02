#[allow(unused_imports)]
use crate::{ExecutionResult, Instruction, MockModule, Runtime, SandboxConfig, SandboxError};
#[allow(unused_imports)]
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Import {
    pub module: String,
    pub name: String,
}
impl Import {
    pub fn new(module: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            module: module.into(),
            name: name.into(),
        }
    }
}
