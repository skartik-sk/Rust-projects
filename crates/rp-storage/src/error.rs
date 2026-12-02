#[allow(unused_imports)]
use crate::{LogOffset, LogStore, StorageEngine};
#[allow(unused_imports)]
use async_trait::async_trait;
#[allow(unused_imports)]
use thiserror::Error as ThisError;

pub type Result<T, E = StorageError> = std::result::Result<T, E>;
impl From<LogOffset> for u64 {
    fn from(offset: LogOffset) -> Self {
        offset.as_u64()
    }
}
#[derive(Debug, ThisError)]
pub enum StorageError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("corrupt data: {0}")]
    CorruptData(String),
    #[error("unsupported operation: {0}")]
    Unsupported(String),
}
impl StorageError {
    pub fn not_found(context: impl Into<String>) -> Self {
        Self::NotFound(context.into())
    }

    pub fn corrupt_data(context: impl Into<String>) -> Self {
        Self::CorruptData(context.into())
    }

    pub fn unsupported(context: impl Into<String>) -> Self {
        Self::Unsupported(context.into())
    }
}
