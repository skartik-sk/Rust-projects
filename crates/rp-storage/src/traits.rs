#[allow(unused_imports)]
use crate::{LogOffset, Result, StorageError};
#[allow(unused_imports)]
use async_trait::async_trait;
#[allow(unused_imports)]
use thiserror::Error as ThisError;

#[async_trait]
pub trait StorageEngine: Send + Sync {
    async fn open(&self) -> Result<()>;
    async fn flush(&self) -> Result<()>;
    async fn close(&self) -> Result<()>;
}
#[async_trait]
pub trait LogStore: Send + Sync {
    async fn append(&self, record: &[u8]) -> Result<LogOffset>;
    async fn read(&self, offset: LogOffset) -> Result<Vec<u8>>;
    async fn len(&self) -> Result<LogOffset>;
    async fn is_empty(&self) -> Result<bool> {
        Ok(self.len().await?.as_u64() == 0)
    }
}
