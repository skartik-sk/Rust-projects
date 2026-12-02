#[allow(unused_imports)]
use crate::{Sequencer, SequencerState, compute_state_root};
#[allow(unused_imports)]
use std::{
    collections::VecDeque,
    ops::RangeInclusive,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequencedTransaction {
    pub sequence: u64,
    pub payload: Vec<u8>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    pub transactions: Vec<SequencedTransaction>,
    pub state_root: [u8; 32],
}
impl Batch {
    pub fn range(&self) -> RangeInclusive<u64> {
        let first = self.transactions.first().map_or(0, |tx| tx.sequence);
        let last = self.transactions.last().map_or(first, |tx| tx.sequence);
        first..=last
    }
}
