#[allow(unused_imports)]
use crate::{
    AlignedBuffer, AppendLog, MAGIC, RecordHeader, Result, StorageError, VERSION, checksum,
};
#[allow(unused_imports)]
use std::{
    fs::OpenOptions,
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};

#[cfg(target_os = "linux")]
pub fn linux_direct_io_supported_by_default() -> bool {
    false
}

#[cfg(not(target_os = "linux"))]
pub fn linux_direct_io_supported_by_default() -> bool {
    false
}

#[cfg(all(target_os = "linux", feature = "linux-direct-io"))]
pub fn open_linux_direct(_path: impl AsRef<Path>) -> Result<AppendLog> {
    Err(StorageError::DirectIoUnsupported)
}

#[cfg(not(all(target_os = "linux", feature = "linux-direct-io")))]
pub fn open_linux_direct(_path: impl AsRef<Path>) -> Result<AppendLog> {
    Err(StorageError::DirectIoUnsupported)
}
