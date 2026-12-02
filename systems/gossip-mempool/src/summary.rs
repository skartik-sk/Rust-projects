#[allow(unused_imports)]
use crate::{
    Cursor, Frame, KIND_PING, KIND_SUMMARY, KIND_TRANSACTIONS, MAGIC, Mempool, PeerId,
    ProtocolError, RoutingTable, Transaction, TxId, hash_with_seed, xor_distance,
};
#[allow(unused_imports)]
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BloomSummary {
    pub(crate) bits: [u64; 4],
}
impl BloomSummary {
    pub fn empty() -> Self {
        Self { bits: [0; 4] }
    }

    pub fn insert(&mut self, tx: &TxId) {
        for seed in [0x9e37_79b9u32, 0x85eb_ca6bu32, 0xc2b2_ae35u32] {
            let bit = hash_with_seed(tx.as_bytes(), seed) % 256;
            self.bits[bit / 64] |= 1u64 << (bit % 64);
        }
    }

    pub fn might_contain(&self, tx: &TxId) -> bool {
        [0x9e37_79b9u32, 0x85eb_ca6bu32, 0xc2b2_ae35u32]
            .into_iter()
            .all(|seed| {
                let bit = hash_with_seed(tx.as_bytes(), seed) % 256;
                (self.bits[bit / 64] & (1u64 << (bit % 64))) != 0
            })
    }
}
impl Default for BloomSummary {
    fn default() -> Self {
        Self::empty()
    }
}
