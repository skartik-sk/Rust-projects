#[allow(unused_imports)]
use crate::{
    AggregatedProof, AggregationError, CpuBackend, DeviceAvailability, Proof, ProofAggregator,
    ProofBackend, StaticDeviceAvailability, validate_batch,
};

pub(crate) struct DigestState {
    lanes: [u64; 4],
}

impl DigestState {
    pub(crate) fn new() -> Self {
        Self {
            lanes: [
                0xcbf2_9ce4_8422_2325,
                0x9ae1_6a3b_2f90_404f,
                0x1000_0000_01b3_0001,
                0x8422_2325_cbf2_9ce4,
            ],
        }
    }

    pub(crate) fn update(&mut self, bytes: &[u8]) {
        for (offset, byte) in bytes.iter().enumerate() {
            let lane = offset % self.lanes.len();
            self.lanes[lane] ^= u64::from(*byte) + ((offset as u64) << 8);
            self.lanes[lane] = self.lanes[lane]
                .wrapping_mul(0x0000_0100_0000_01b3)
                .rotate_left(13);
        }
    }

    pub(crate) fn finish(self) -> [u8; 32] {
        let mut digest = [0_u8; 32];
        for (index, lane) in self.lanes.into_iter().enumerate() {
            digest[index * 8..(index + 1) * 8].copy_from_slice(&lane.to_le_bytes());
        }
        digest
    }
}
