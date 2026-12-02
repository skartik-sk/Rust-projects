#[allow(unused_imports)]
use crate::{
    BloomSummary, Cursor, Frame, KIND_PING, KIND_SUMMARY, KIND_TRANSACTIONS, MAGIC, Mempool,
    PeerId, RoutingTable, Transaction, TxId, hash_with_seed, xor_distance,
};
#[allow(unused_imports)]
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocolError {
    Truncated,
    BadMagic,
    UnknownFrame(u8),
    LengthOverflow,
    TrailingBytes,
}
impl std::fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Truncated => f.write_str("truncated frame"),
            Self::BadMagic => f.write_str("bad frame magic"),
            Self::UnknownFrame(kind) => write!(f, "unknown frame kind {kind}"),
            Self::LengthOverflow => f.write_str("length exceeds protocol range"),
            Self::TrailingBytes => f.write_str("frame has trailing bytes"),
        }
    }
}
impl std::error::Error for ProtocolError {}
