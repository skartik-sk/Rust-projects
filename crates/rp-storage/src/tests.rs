use crate::*;

#[test]
fn log_offset_is_typed_and_incrementable() {
    let offset = LogOffset::new(41);

    assert_eq!(offset.as_u64(), 41);
    assert_eq!(offset.next().as_u64(), 42);
}

#[test]
fn storage_error_display_includes_context() {
    let err = StorageError::not_found("segment 7");

    assert!(err.to_string().contains("segment 7"));
}
