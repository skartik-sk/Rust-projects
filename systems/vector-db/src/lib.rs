mod distance;
mod index;
mod persistence;
mod types;

pub use distance::DistanceMetric;
pub(crate) use distance::cosine_distance;
pub use index::VectorIndex;
#[cfg(feature = "mmap")]
pub use persistence::MmapPersistenceBoundary;
pub use persistence::{FilePersistence, PersistenceBoundary};
pub use types::{HnswParams, IndexConfig, IndexKind, SearchHit, VectorError, VectorRecord};

#[cfg(test)]
mod tests;
