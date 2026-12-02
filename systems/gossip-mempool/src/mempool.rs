#[allow(unused_imports)]
use crate::{
    BloomSummary, Cursor, Frame, KIND_PING, KIND_SUMMARY, KIND_TRANSACTIONS, MAGIC, PeerId,
    ProtocolError, RoutingTable, Transaction, TxId, hash_with_seed, xor_distance,
};
#[allow(unused_imports)]
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Debug, Clone, Default)]
pub struct Mempool {
    transactions: BTreeMap<TxId, Transaction>,
}
impl Mempool {
    pub fn insert(&mut self, tx: Transaction) -> bool {
        self.transactions.insert(tx.id, tx).is_none()
    }

    pub fn extend(&mut self, txs: impl IntoIterator<Item = Transaction>) {
        for tx in txs {
            self.insert(tx);
        }
    }

    pub fn contains(&self, id: &TxId) -> bool {
        self.transactions.contains_key(id)
    }

    pub fn len(&self) -> usize {
        self.transactions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.transactions.is_empty()
    }

    pub fn summary(&self) -> BloomSummary {
        let mut summary = BloomSummary::empty();
        for id in self.transactions.keys() {
            summary.insert(id);
        }
        summary
    }

    pub fn missing_from_summary(&self, remote: &BloomSummary) -> Vec<Transaction> {
        self.transactions
            .values()
            .filter(|tx| !remote.might_contain(&tx.id))
            .cloned()
            .collect()
    }
}
