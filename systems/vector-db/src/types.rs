#[allow(unused_imports)]
use crate::{DistanceMetric, FilePersistence, PersistenceBoundary, VectorIndex, cosine_distance};
#[allow(unused_imports)]
use std::{cmp::Ordering, fs, io, path::Path};

#[derive(Clone, Debug, PartialEq)]
pub struct VectorRecord {
    pub id: String,
    pub vector: Vec<f32>,
}
impl VectorRecord {
    pub fn new(id: impl Into<String>, vector: Vec<f32>) -> Self {
        Self {
            id: id.into(),
            vector,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SearchHit {
    pub id: String,
    pub score: f32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IndexKind {
    Exact,
    HnswReady(HnswParams),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HnswParams {
    pub max_neighbors: usize,
    pub ef_construction: usize,
}
impl Default for HnswParams {
    fn default() -> Self {
        Self {
            max_neighbors: 8,
            ef_construction: 32,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexConfig {
    pub dimensions: usize,
    pub metric: DistanceMetric,
    pub kind: IndexKind,
}
impl IndexConfig {
    pub fn exact(dimensions: usize, metric: DistanceMetric) -> Self {
        Self {
            dimensions,
            metric,
            kind: IndexKind::Exact,
        }
    }

    pub fn hnsw_ready(dimensions: usize, metric: DistanceMetric, params: HnswParams) -> Self {
        Self {
            dimensions,
            metric,
            kind: IndexKind::HnswReady(params),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum VectorError {
    DimensionMismatch { expected: usize, actual: usize },
    EmptyVector,
    InvalidK,
    Io(String),
    CorruptSnapshot(String),
}
impl From<io::Error> for VectorError {
    fn from(error: io::Error) -> Self {
        Self::Io(error.to_string())
    }
}
