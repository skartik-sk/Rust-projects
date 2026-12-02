use std::{
    io::{Seek, SeekFrom, Write},
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

use crate::*;

#[test]
fn aligned_buffer_honors_requested_alignment() {
    let buffer = AlignedBuffer::new(4096, 4096).unwrap();

    assert_eq!((buffer.as_ptr() as usize) % 4096, 0);
    assert_eq!(buffer.as_slice().len(), 4096);
}

#[test]
fn append_and_read_records_from_file_backed_log() {
    let dir = test_dir();
    let path = dir.join("records.log");
    let mut log = AppendLog::open(&path).unwrap();

    let first = log.append(b"alpha").unwrap();
    let second = log.append(b"beta").unwrap();
    log.flush().unwrap();

    assert_eq!(log.read(first).unwrap(), b"alpha");
    assert_eq!(log.read(second).unwrap(), b"beta");
}

#[test]
fn detects_payload_corruption() {
    let dir = test_dir();
    let path = dir.join("records.log");
    let mut log = AppendLog::open(&path).unwrap();
    let offset = log.append(b"stable").unwrap();
    log.flush().unwrap();

    let mut file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
    file.seek(SeekFrom::Start(offset + RecordHeader::LEN as u64 + 2))
        .unwrap();
    file.write_all(&[0xff]).unwrap();
    file.flush().unwrap();

    let mut reopened = AppendLog::open(&path).unwrap();
    assert!(matches!(
        reopened.read(offset),
        Err(StorageError::ChecksumMismatch { .. })
    ));
}

fn test_dir() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);

    let path = std::env::temp_dir().join(format!(
        "direct-storage-test-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&path).unwrap();
    path
}
