use crate::*;

#[test]
fn secret_debug_output_is_redacted() {
    let secret = SecretBytes::new(b"super-secret".to_vec());
    let record = VaultRecord::new("api-key", secret, "integration-test");

    let debug = format!("{record:?}");

    assert!(debug.contains("api-key"));
    assert!(debug.contains("<redacted>"));
    assert!(!debug.contains("super-secret"));
}

#[test]
fn mock_backend_put_get_sign_and_delete_lifecycle() {
    let backend = MockHardwareBackend::default();
    let record = VaultRecord::new("token", SecretBytes::new(b"abc123".to_vec()), "unit-test");

    backend.put(record.clone()).unwrap();

    let fetched = backend.get("token").unwrap();
    assert_eq!(fetched.metadata.name, "token");
    assert_eq!(fetched.expose_secret(), b"abc123");

    let sig1 = backend.sign("token", b"message").unwrap();
    let sig2 = backend.sign("token", b"message").unwrap();
    assert_eq!(sig1, sig2);
    assert_ne!(sig1, backend.sign("token", b"other").unwrap());

    backend.delete("token").unwrap();
    assert_eq!(backend.get("token"), None);
}
