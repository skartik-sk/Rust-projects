#[allow(unused_imports)]
use crate::{
    AlignedBuffer, AppendLog, Result, StorageError, linux_direct_io_supported_by_default,
    open_linux_direct,
};
#[allow(unused_imports)]
use std::{
    fs::OpenOptions,
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};

pub(crate) const MAGIC: u32 = 0x4453_4c47;
pub(crate) const VERSION: u16 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordHeader {
    pub payload_len: u32,
    pub checksum: u32,
}
impl RecordHeader {
    pub const LEN: usize = 16;

    pub(crate) fn new(payload: &[u8]) -> Result<Self> {
        let payload_len = u32::try_from(payload.len()).map_err(|_| StorageError::LengthOverflow)?;
        Ok(Self {
            payload_len,
            checksum: checksum(payload),
        })
    }

    pub(crate) fn encode(self) -> [u8; Self::LEN] {
        let mut out = [0u8; Self::LEN];
        out[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        out[4..6].copy_from_slice(&VERSION.to_le_bytes());
        out[6..8].copy_from_slice(&0u16.to_le_bytes());
        out[8..12].copy_from_slice(&self.payload_len.to_le_bytes());
        out[12..16].copy_from_slice(&self.checksum.to_le_bytes());
        out
    }

    pub(crate) fn decode(bytes: [u8; Self::LEN], offset: u64) -> Result<Self> {
        let magic = u32::from_le_bytes(bytes[0..4].try_into().expect("slice has length 4"));
        let version = u16::from_le_bytes(bytes[4..6].try_into().expect("slice has length 2"));
        if magic != MAGIC || version != VERSION {
            return Err(StorageError::InvalidHeader { offset });
        }

        Ok(Self {
            payload_len: u32::from_le_bytes(bytes[8..12].try_into().expect("slice has length 4")),
            checksum: u32::from_le_bytes(bytes[12..16].try_into().expect("slice has length 4")),
        })
    }
}
pub(crate) fn checksum(payload: &[u8]) -> u32 {
    let mut hash = 0x811c_9dc5u32;
    for byte in payload {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}
