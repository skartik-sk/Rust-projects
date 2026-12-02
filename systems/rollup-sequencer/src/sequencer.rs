#[allow(unused_imports)]
use crate::{Batch, SequencedTransaction};
#[allow(unused_imports)]
use std::{
    collections::VecDeque,
    ops::RangeInclusive,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

#[derive(Debug, Default)]
pub struct Sequencer {
    inner: Mutex<SequencerState>,
}
#[derive(Debug)]
pub(crate) struct SequencerState {
    pub(crate) next_sequence: u64,
    pub(crate) pending: VecDeque<SequencedTransaction>,
    pub(crate) state_root: [u8; 32],
}
impl Default for SequencerState {
    fn default() -> Self {
        Self {
            next_sequence: 1,
            pending: VecDeque::new(),
            state_root: [0; 32],
        }
    }
}
impl Sequencer {
    pub fn ingest(&self, payload: Vec<u8>) -> SequencedTransaction {
        let mut inner = self.inner.lock().expect("sequencer mutex poisoned");
        let tx = SequencedTransaction {
            sequence: inner.next_sequence,
            payload,
        };
        inner.next_sequence += 1;
        inner.pending.push_back(tx.clone());
        tx
    }

    pub fn create_batch(&self, max_transactions: usize) -> Option<Batch> {
        if max_transactions == 0 {
            return None;
        }

        let mut inner = self.inner.lock().expect("sequencer mutex poisoned");
        if inner.pending.is_empty() {
            return None;
        }

        let mut transactions = Vec::with_capacity(max_transactions.min(inner.pending.len()));
        for _ in 0..max_transactions {
            let Some(tx) = inner.pending.pop_front() else {
                break;
            };
            transactions.push(tx);
        }

        let state_root = compute_state_root(inner.state_root, &transactions);
        inner.state_root = state_root;

        Some(Batch {
            transactions,
            state_root,
        })
    }

    pub fn pending_len(&self) -> usize {
        self.inner
            .lock()
            .expect("sequencer mutex poisoned")
            .pending
            .len()
    }
}
pub(crate) fn compute_state_root(
    previous_root: [u8; 32],
    transactions: &[SequencedTransaction],
) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&previous_root);
    for tx in transactions {
        hasher.update(&tx.sequence.to_le_bytes());
        hasher.update(&(tx.payload.len() as u64).to_le_bytes());
        hasher.update(&tx.payload);
    }
    *hasher.finalize().as_bytes()
}
