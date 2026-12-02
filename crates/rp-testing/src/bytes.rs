#[allow(unused_imports)]
use crate::TempFixture;
#[allow(unused_imports)]
use std::{
    fs, io,
    path::{Path, PathBuf},
};
#[allow(unused_imports)]
use tempfile::TempDir;

pub fn deterministic_bytes(seed: impl AsRef<[u8]>, len: usize) -> Vec<u8> {
    let mut state = fnv1a64(seed.as_ref());
    let mut bytes = Vec::with_capacity(len);

    while bytes.len() < len {
        state = xorshift64(state);
        bytes.extend_from_slice(&state.to_le_bytes());
    }

    bytes.truncate(len);
    bytes
}
pub(crate) fn fnv1a64(input: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325;
    for byte in input {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}
pub(crate) fn xorshift64(mut state: u64) -> u64 {
    if state == 0 {
        state = 0x9e37_79b9_7f4a_7c15;
    }
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    state
}
