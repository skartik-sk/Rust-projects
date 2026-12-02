#[allow(unused_imports)]
use crate::{
    BloomSummary, Mempool, PeerId, ProtocolError, RoutingTable, Transaction, TxId, hash_with_seed,
    xor_distance,
};
#[allow(unused_imports)]
use std::collections::{BTreeSet, HashMap};

pub(crate) const MAGIC: &[u8; 4] = b"GMP1";
pub(crate) const KIND_PING: u8 = 1;
pub(crate) const KIND_SUMMARY: u8 = 2;
pub(crate) const KIND_TRANSACTIONS: u8 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Frame {
    Ping { from: PeerId },
    Summary(BloomSummary),
    Transactions(Vec<Transaction>),
}
impl Frame {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(MAGIC);
        match self {
            Self::Ping { from } => {
                out.push(KIND_PING);
                out.extend_from_slice(from.as_bytes());
            }
            Self::Summary(summary) => {
                out.push(KIND_SUMMARY);
                for word in summary.bits {
                    out.extend_from_slice(&word.to_le_bytes());
                }
            }
            Self::Transactions(transactions) => {
                out.push(KIND_TRANSACTIONS);
                out.extend_from_slice(&(transactions.len() as u32).to_le_bytes());
                for tx in transactions {
                    out.extend_from_slice(tx.id.as_bytes());
                    out.extend_from_slice(&(tx.payload.len() as u32).to_le_bytes());
                    out.extend_from_slice(&tx.payload);
                }
            }
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, ProtocolError> {
        let mut cursor = Cursor::new(bytes);
        let magic = cursor.take(4)?;
        if magic != MAGIC {
            return Err(ProtocolError::BadMagic);
        }

        let kind = cursor.u8()?;
        let frame = match kind {
            KIND_PING => {
                let from = PeerId(cursor.array_32()?);
                Self::Ping { from }
            }
            KIND_SUMMARY => {
                let mut bits = [0u64; 4];
                for word in &mut bits {
                    *word = cursor.u64()?;
                }
                Self::Summary(BloomSummary { bits })
            }
            KIND_TRANSACTIONS => {
                let count = cursor.u32()? as usize;
                let mut transactions = Vec::with_capacity(count);
                for _ in 0..count {
                    let id = TxId(cursor.array_32()?);
                    let len = cursor.u32()? as usize;
                    let payload = cursor.take(len)?.to_vec();
                    transactions.push(Transaction { id, payload });
                }
                Self::Transactions(transactions)
            }
            other => return Err(ProtocolError::UnknownFrame(other)),
        };

        if cursor.remaining() != 0 {
            return Err(ProtocolError::TrailingBytes);
        }
        Ok(frame)
    }
}
pub(crate) struct Cursor<'a> {
    pub(crate) bytes: &'a [u8],
    pub(crate) offset: usize,
}
impl<'a> Cursor<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.offset)
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], ProtocolError> {
        let end = self
            .offset
            .checked_add(len)
            .ok_or(ProtocolError::LengthOverflow)?;
        if end > self.bytes.len() {
            return Err(ProtocolError::Truncated);
        }
        let slice = &self.bytes[self.offset..end];
        self.offset = end;
        Ok(slice)
    }

    fn u8(&mut self) -> Result<u8, ProtocolError> {
        Ok(self.take(1)?[0])
    }

    fn u32(&mut self) -> Result<u32, ProtocolError> {
        let bytes: [u8; 4] = self
            .take(4)?
            .try_into()
            .expect("cursor returned exactly 4 bytes");
        Ok(u32::from_le_bytes(bytes))
    }

    fn u64(&mut self) -> Result<u64, ProtocolError> {
        let bytes: [u8; 8] = self
            .take(8)?
            .try_into()
            .expect("cursor returned exactly 8 bytes");
        Ok(u64::from_le_bytes(bytes))
    }

    fn array_32(&mut self) -> Result<[u8; 32], ProtocolError> {
        Ok(self
            .take(32)?
            .try_into()
            .expect("cursor returned exactly 32 bytes"))
    }
}
