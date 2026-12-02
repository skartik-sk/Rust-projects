#[allow(unused_imports)]
use crate::{
    AppendLog, MAGIC, RecordHeader, Result, StorageError, VERSION, checksum,
    linux_direct_io_supported_by_default, open_linux_direct,
};
#[allow(unused_imports)]
use std::{
    fs::OpenOptions,
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};

pub struct AlignedBuffer {
    storage: Vec<u8>,
    offset: usize,
    len: usize,
    alignment: usize,
}
impl AlignedBuffer {
    pub fn new(len: usize, alignment: usize) -> Result<Self> {
        if alignment == 0 || !alignment.is_power_of_two() {
            return Err(StorageError::InvalidAlignment);
        }

        let storage = vec![0; len.saturating_add(alignment)];
        let base = storage.as_ptr() as usize;
        let aligned = (base + alignment - 1) & !(alignment - 1);
        let offset = aligned - base;

        Ok(Self {
            storage,
            offset,
            len,
            alignment,
        })
    }

    pub fn alignment(&self) -> usize {
        self.alignment
    }

    pub fn as_ptr(&self) -> *const u8 {
        self.as_slice().as_ptr()
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.storage[self.offset..self.offset + self.len]
    }

    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        &mut self.storage[self.offset..self.offset + self.len]
    }
}
