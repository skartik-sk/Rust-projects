mod config;
mod error;
mod features;
mod imports;
mod instruction;
mod module;
mod runtime;

pub use config::SandboxConfig;
pub use error::SandboxError;
#[cfg(feature = "wasmtime")]
pub use features::wasmtime_backend;
pub use imports::Import;
pub use instruction::Instruction;
pub use module::MockModule;
pub use runtime::{ExecutionResult, Runtime};

#[cfg(test)]
mod tests;
