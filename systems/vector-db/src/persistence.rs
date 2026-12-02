#[allow(unused_imports)]
use crate::{
    DistanceMetric, HnswParams, IndexConfig, IndexKind, SearchHit, VectorError, VectorIndex,
    VectorRecord, cosine_distance,
};
#[allow(unused_imports)]
use std::{cmp::Ordering, fs, io, path::Path};

pub trait PersistenceBoundary {
    fn persist(&self, index: &VectorIndex, path: &Path) -> Result<(), VectorError>;
    fn restore(&self, path: &Path, config: IndexConfig) -> Result<VectorIndex, VectorError>;
}
#[derive(Clone, Debug, Default)]
pub struct FilePersistence;
impl PersistenceBoundary for FilePersistence {
    fn persist(&self, index: &VectorIndex, path: &Path) -> Result<(), VectorError> {
        index.save(path)
    }

    fn restore(&self, path: &Path, config: IndexConfig) -> Result<VectorIndex, VectorError> {
        VectorIndex::load(path, config)
    }
}
#[cfg(feature = "mmap")]
pub trait MmapPersistenceBoundary: PersistenceBoundary {
    fn map_readonly(&self, path: &Path) -> Result<Vec<u8>, VectorError>;
}
