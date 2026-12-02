use crate::*;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn fixture(name: &str, bytes: &[u8]) -> PathBuf {
    let mut path = std::env::temp_dir();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    path.push(format!("log-aggregator-{name}-{nonce}.log"));
    fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn scans_invalid_utf8_logs_as_bytes() {
    let path = fixture(
        "invalid-utf8",
        b"level=info user=alice msg=ok\nlevel=warn user=bob msg=\xffbad\n",
    );
    let scanner = LogScanner::with_chunk_size(8);

    assert_eq!(scanner.count_lines(&path).unwrap(), 2);

    let matches = scanner.grep(&path, b"\xffbad").unwrap();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].line_number, 2);
    assert_eq!(matches[0].line, b"level=warn user=bob msg=\xffbad");

    let top_users = scanner.top_key_value(&path, b"user", 10).unwrap();
    assert_eq!(
        top_users,
        vec![(b"alice".to_vec(), 1), (b"bob".to_vec(), 1)]
    );
}

#[test]
fn handles_lines_and_fields_across_chunk_boundaries() {
    let path = fixture(
        "boundaries",
        b"ts=1 status=200 msg=aaaa\n\
          ts=2 status=500 msg=needle-split-across-worker-chunks\n\
          ts=3 status=500 msg=tail-without-newline",
    );
    let scanner = LogScanner::with_chunk_size(11);

    assert_eq!(scanner.count_lines(&path).unwrap(), 3);

    let matches = scanner.grep(&path, b"needle-split").unwrap();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].line_number, 2);

    let top_status = scanner.top_key_value(&path, b"status", 2).unwrap();
    assert_eq!(top_status, vec![(b"500".to_vec(), 2), (b"200".to_vec(), 1)]);
}
