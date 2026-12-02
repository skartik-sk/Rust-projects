use crate::*;

#[test]
fn hash_bytes_wraps_blake3_output() {
    let hash = Hash::digest(b"abc");

    assert_eq!(hash.as_bytes().len(), 32);
    assert_eq!(hash.to_hex().len(), 64);
    assert_eq!(hash, Hash::from_bytes(*blake3::hash(b"abc").as_bytes()));
}

#[test]
fn secret_bytes_exposes_secret_without_clone_or_debug_contents() {
    let secret = SecretBytes::new(vec![1, 2, 3, 4]);

    assert_eq!(secret.expose(), &[1, 2, 3, 4]);
    assert!(!format!("{secret:?}").contains("1, 2, 3, 4"));
}
