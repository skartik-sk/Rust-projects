mod error;
mod offset;
mod traits;

pub use error::{Result, StorageError};
pub use offset::LogOffset;
pub use traits::{LogStore, StorageEngine};

#[cfg(test)]
mod tests;
