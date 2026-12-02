#[allow(unused_imports)]
use crate::{ExecutionResult, Import, MockModule, Runtime, SandboxConfig, SandboxError};
#[allow(unused_imports)]
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Const(i64),
    Add(i64),
    Mul(i64),
    GrowMemory(u64),
}
