use crate::*;
use std::fs;

#[test]
fn temp_fixture_creates_files_under_temp_directory() {
    let fixture = TempFixture::new("storage").expect("fixture");
    let path = fixture.path().join("log.bin");

    fs::write(&path, b"entry").expect("write fixture file");

    assert_eq!(fs::read(path).expect("read fixture file"), b"entry");
    assert!(fixture.path().ends_with("storage"));
}

#[test]
fn deterministic_bytes_are_stable_and_seed_sensitive() {
    let first = deterministic_bytes("node-a", 32);
    let second = deterministic_bytes("node-a", 32);
    let different = deterministic_bytes("node-b", 32);

    assert_eq!(first, second);
    assert_ne!(first, different);
    assert_eq!(first.len(), 32);
}
