#[allow(unused_imports)]
use crate::{Import, Instruction, MockModule, SandboxConfig, SandboxError};
#[allow(unused_imports)]
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionResult {
    pub value: i64,
    pub gas_used: u64,
    pub memory_used_bytes: u64,
}
#[derive(Debug, Clone)]
pub struct Runtime {
    config: SandboxConfig,
}
impl Runtime {
    pub fn new(config: SandboxConfig) -> Self {
        Self { config }
    }

    pub fn execute(&self, module: &MockModule) -> Result<ExecutionResult, SandboxError> {
        self.validate_imports(module)?;

        let mut gas_used = 0u64;
        let mut memory_used_bytes = 0u64;
        let mut value = 0i64;
        let mut initialized = false;

        for instruction in &module.instructions {
            if gas_used >= self.config.gas_limit {
                return Err(SandboxError::GasExhausted {
                    limit: self.config.gas_limit,
                    used: gas_used,
                });
            }
            gas_used += 1;

            match *instruction {
                Instruction::Const(next) => {
                    value = next;
                    initialized = true;
                }
                Instruction::Add(delta) => {
                    if !initialized {
                        return Err(SandboxError::StackUnderflow);
                    }
                    value = value
                        .checked_add(delta)
                        .ok_or(SandboxError::IntegerOverflow)?;
                }
                Instruction::Mul(factor) => {
                    if !initialized {
                        return Err(SandboxError::StackUnderflow);
                    }
                    value = value
                        .checked_mul(factor)
                        .ok_or(SandboxError::IntegerOverflow)?;
                }
                Instruction::GrowMemory(bytes) => {
                    memory_used_bytes = memory_used_bytes.checked_add(bytes).ok_or(
                        SandboxError::MemoryLimitExceeded {
                            limit: self.config.memory_limit_bytes,
                            requested: u64::MAX,
                        },
                    )?;
                    if memory_used_bytes > self.config.memory_limit_bytes {
                        return Err(SandboxError::MemoryLimitExceeded {
                            limit: self.config.memory_limit_bytes,
                            requested: memory_used_bytes,
                        });
                    }
                }
            }
        }

        Ok(ExecutionResult {
            value,
            gas_used,
            memory_used_bytes,
        })
    }

    pub(crate) fn validate_imports(&self, module: &MockModule) -> Result<(), SandboxError> {
        for import in &module.imports {
            if !self.config.allowed_imports.contains(import) {
                return Err(SandboxError::ForbiddenImport {
                    module: import.module.clone(),
                    name: import.name.clone(),
                });
            }
        }
        Ok(())
    }
}
impl Default for Runtime {
    fn default() -> Self {
        Self::new(SandboxConfig::default())
    }
}
