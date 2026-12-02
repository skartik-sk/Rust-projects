#[allow(unused_imports)]
use crate::{LogStore, Result, StorageEngine, StorageError};
#[allow(unused_imports)]
use async_trait::async_trait;
#[allow(unused_imports)]
use thiserror::Error as ThisError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LogOffset(u64);
impl LogOffset {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn as_u64(self) -> u64 {
        self.0
    }

    pub const fn next(self) -> Self {
        Self(self.0 + 1)
    }
}
impl From<u64> for LogOffset {
    fn from(value: u64) -> Self {
        Self::new(value)
    }
}
