#[allow(unused_imports)]
use crate::{
    BloomSummary, Cursor, Frame, KIND_PING, KIND_SUMMARY, KIND_TRANSACTIONS, MAGIC, Mempool,
    ProtocolError, RoutingTable, Transaction,
};
#[allow(unused_imports)]
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PeerId(pub(crate) [u8; 32]);
impl PeerId {
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TxId(pub(crate) [u8; 32]);
impl TxId {
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}
pub(crate) fn hash_with_seed(bytes: &[u8; 32], seed: u32) -> usize {
    let mut hash = seed;
    for byte in bytes {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(0x0100_0193);
        hash ^= hash >> 13;
    }
    hash as usize
}
pub(crate) fn xor_distance(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (idx, byte) in out.iter_mut().enumerate() {
        *byte = left[idx] ^ right[idx];
    }
    out
}
