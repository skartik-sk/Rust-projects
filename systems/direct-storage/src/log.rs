#[allow(unused_imports)]
use crate::{
    AlignedBuffer, MAGIC, RecordHeader, Result, StorageError, VERSION, checksum,
    linux_direct_io_supported_by_default, open_linux_direct,
};
#[allow(unused_imports)]
use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};

pub struct AppendLog {
    file: File,
}
impl AppendLog {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(path)?;
        Ok(Self { file })
    }

    pub fn append(&mut self, payload: &[u8]) -> Result<u64> {
        let header = RecordHeader::new(payload)?;
        let offset = self.file.seek(SeekFrom::End(0))?;
        self.file.write_all(&header.encode())?;
        self.file.write_all(payload)?;
        Ok(offset)
    }

    pub fn read(&mut self, offset: u64) -> Result<Vec<u8>> {
        self.file.seek(SeekFrom::Start(offset))?;
        let mut header_bytes = [0u8; RecordHeader::LEN];
        self.file.read_exact(&mut header_bytes)?;
        let header = RecordHeader::decode(header_bytes, offset)?;
        let mut payload = vec![0; header.payload_len as usize];
        self.file.read_exact(&mut payload)?;
        let actual = checksum(&payload);

        if actual != header.checksum {
            return Err(StorageError::ChecksumMismatch {
                expected: header.checksum,
                actual,
            });
        }

        Ok(payload)
    }

    pub fn flush(&mut self) -> Result<()> {
        self.file.sync_data()?;
        Ok(())
    }
}
