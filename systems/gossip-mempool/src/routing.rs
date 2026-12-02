#[allow(unused_imports)]
use crate::{
    BloomSummary, Cursor, Frame, KIND_PING, KIND_SUMMARY, KIND_TRANSACTIONS, MAGIC, Mempool,
    PeerId, ProtocolError, Transaction, TxId, hash_with_seed, xor_distance,
};
#[allow(unused_imports)]
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Clone)]
pub struct RoutingTable {
    local: PeerId,
    capacity: usize,
    peers: Vec<PeerId>,
}
impl RoutingTable {
    pub fn new(local: PeerId, capacity: usize) -> Self {
        Self {
            local,
            capacity: capacity.max(1),
            peers: Vec::new(),
        }
    }

    pub fn insert(&mut self, peer: PeerId) -> bool {
        if peer == self.local || self.peers.contains(&peer) {
            return false;
        }
        self.peers.push(peer);
        self.peers
            .sort_by_key(|peer| xor_distance(peer.as_bytes(), self.local.as_bytes()));
        self.peers.truncate(self.capacity);
        true
    }

    pub fn nearest(&self, tx: &TxId, limit: usize) -> Vec<PeerId> {
        let mut peers = self.peers.clone();
        peers.sort_by_key(|peer| xor_distance(peer.as_bytes(), tx.as_bytes()));
        peers.truncate(limit);
        peers
    }
}
