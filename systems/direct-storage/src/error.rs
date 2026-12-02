#[allow(unused_imports)]
use crate::{
    AlignedBuffer, AppendLog, MAGIC, RecordHeader, VERSION, checksum,
    linux_direct_io_supported_by_default, open_linux_direct,
};
#[allow(unused_imports)]
use std::{
    fs::OpenOptions,
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};

#[derive(Debug)]
pub enum StorageError {
    Io(std::io::Error),
    DirectIoUnsupported,
    InvalidAlignment,
    InvalidHeader { offset: u64 },
    ChecksumMismatch { expected: u32, actual: u32 },
    LengthOverflow,
}
impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::DirectIoUnsupported => f.write_str("direct I/O is not implemented by default"),
            Self::InvalidAlignment => f.write_str("alignment must be a non-zero power of two"),
            Self::InvalidHeader { offset } => write!(f, "invalid record header at offset {offset}"),
            Self::ChecksumMismatch { expected, actual } => {
                write!(
                    f,
                    "checksum mismatch: expected {expected:#x}, got {actual:#x}"
                )
            }
            Self::LengthOverflow => f.write_str("record length exceeds supported range"),
        }
    }
}
impl std::error::Error for StorageError {}
impl From<std::io::Error> for StorageError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}
pub type Result<T> = std::result::Result<T, StorageError>;
