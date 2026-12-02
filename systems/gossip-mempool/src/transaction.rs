#[allow(unused_imports)]
use crate::{
    BloomSummary, Cursor, Frame, KIND_PING, KIND_SUMMARY, KIND_TRANSACTIONS, MAGIC, Mempool,
    PeerId, ProtocolError, RoutingTable, TxId, hash_with_seed, xor_distance,
};
#[allow(unused_imports)]
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub id: TxId,
    pub payload: Vec<u8>,
}
impl Transaction {
    pub fn new(id: TxId, payload: Vec<u8>) -> Self {
        Self { id, payload }
    }
}
