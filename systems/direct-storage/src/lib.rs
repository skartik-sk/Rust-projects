mod buffer;
mod error;
mod log;
mod platform;
mod record;

pub use buffer::AlignedBuffer;
pub use error::{Result, StorageError};
pub use log::AppendLog;
pub use platform::{linux_direct_io_supported_by_default, open_linux_direct};
pub use record::RecordHeader;
pub(crate) use record::{MAGIC, VERSION, checksum};

#[cfg(test)]
mod tests;
