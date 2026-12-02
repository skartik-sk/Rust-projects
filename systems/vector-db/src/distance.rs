#[allow(unused_imports)]
use crate::{
    FilePersistence, HnswParams, IndexConfig, IndexKind, PersistenceBoundary, SearchHit,
    VectorError, VectorIndex, VectorRecord,
};
#[allow(unused_imports)]
use std::{cmp::Ordering, fs, io, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistanceMetric {
    Cosine,
    L2,
    Dot,
}
impl DistanceMetric {
    pub fn score(&self, left: &[f32], right: &[f32]) -> Result<f32, VectorError> {
        if left.len() != right.len() {
            return Err(VectorError::DimensionMismatch {
                expected: left.len(),
                actual: right.len(),
            });
        }

        match self {
            Self::Cosine => cosine_distance(left, right),
            Self::L2 => Ok(left
                .iter()
                .zip(right)
                .map(|(a, b)| {
                    let delta = a - b;
                    delta * delta
                })
                .sum::<f32>()
                .sqrt()),
            Self::Dot => Ok(-left.iter().zip(right).map(|(a, b)| a * b).sum::<f32>()),
        }
    }
}
pub(crate) fn cosine_distance(left: &[f32], right: &[f32]) -> Result<f32, VectorError> {
    let dot = left.iter().zip(right).map(|(a, b)| a * b).sum::<f32>();
    let left_norm = left.iter().map(|value| value * value).sum::<f32>().sqrt();
    let right_norm = right.iter().map(|value| value * value).sum::<f32>().sqrt();
    if left_norm == 0.0 || right_norm == 0.0 {
        return Err(VectorError::EmptyVector);
    }
    Ok(1.0 - (dot / (left_norm * right_norm)))
}
