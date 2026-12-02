#[allow(unused_imports)]
use crate::{
    DistanceMetric, FilePersistence, HnswParams, IndexConfig, IndexKind, PersistenceBoundary,
    SearchHit, VectorError, VectorRecord, cosine_distance,
};
#[allow(unused_imports)]
use std::{cmp::Ordering, fs, io, path::Path};

#[derive(Clone, Debug)]
pub struct VectorIndex {
    config: IndexConfig,
    records: Vec<VectorRecord>,
    graph: Vec<Vec<usize>>,
}
impl VectorIndex {
    pub fn new(config: IndexConfig) -> Self {
        Self {
            config,
            records: Vec::new(),
            graph: Vec::new(),
        }
    }

    pub fn insert(&mut self, record: VectorRecord) -> Result<(), VectorError> {
        self.validate_vector(&record.vector)?;
        let neighbors = self.neighbors_for(&record.vector)?;
        let new_index = self.records.len();
        self.records.push(record);
        self.graph.push(neighbors.clone());

        for neighbor in neighbors {
            if let Some(edges) = self.graph.get_mut(neighbor) {
                edges.push(new_index);
                edges.sort_unstable();
                edges.dedup();
                if let IndexKind::HnswReady(params) = &self.config.kind {
                    edges.truncate(params.max_neighbors);
                }
            }
        }

        Ok(())
    }

    pub fn search(&self, query: &[f32], k: usize) -> Result<Vec<SearchHit>, VectorError> {
        self.validate_vector(query)?;
        if k == 0 {
            return Err(VectorError::InvalidK);
        }

        let mut hits = self
            .records
            .iter()
            .map(|record| {
                self.config
                    .metric
                    .score(query, &record.vector)
                    .map(|score| SearchHit {
                        id: record.id.clone(),
                        score,
                    })
            })
            .collect::<Result<Vec<_>, _>>()?;

        hits.sort_by(|left, right| {
            left.score
                .partial_cmp(&right.score)
                .unwrap_or(Ordering::Equal)
                .then_with(|| left.id.cmp(&right.id))
        });
        hits.truncate(k.min(hits.len()));
        Ok(hits)
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    pub fn graph_neighbors(&self, index: usize) -> Option<&[usize]> {
        self.graph.get(index).map(Vec::as_slice)
    }

    pub fn save<P: AsRef<Path>>(&self, path: P) -> Result<(), VectorError> {
        fs::write(path, self.to_snapshot_bytes()).map_err(VectorError::from)
    }

    pub fn load<P: AsRef<Path>>(path: P, config: IndexConfig) -> Result<Self, VectorError> {
        let bytes = fs::read(path).map_err(VectorError::from)?;
        Self::from_snapshot_bytes(config, &bytes)
    }

    pub fn to_snapshot_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"VDB1\n");
        for record in &self.records {
            out.extend_from_slice(record.id.as_bytes());
            out.push(b'\t');
            for (index, value) in record.vector.iter().enumerate() {
                if index > 0 {
                    out.push(b',');
                }
                out.extend_from_slice(value.to_string().as_bytes());
            }
            out.push(b'\n');
        }
        out
    }

    pub fn from_snapshot_bytes(config: IndexConfig, bytes: &[u8]) -> Result<Self, VectorError> {
        let text = std::str::from_utf8(bytes)
            .map_err(|error| VectorError::CorruptSnapshot(error.to_string()))?;
        let Some(rest) = text.strip_prefix("VDB1\n") else {
            return Err(VectorError::CorruptSnapshot("missing VDB1 header".into()));
        };

        let mut index = Self::new(config);
        for line in rest.lines().filter(|line| !line.is_empty()) {
            let (id, values) = line
                .split_once('\t')
                .ok_or_else(|| VectorError::CorruptSnapshot("missing record delimiter".into()))?;
            let vector = values
                .split(',')
                .map(|value| {
                    value
                        .parse::<f32>()
                        .map_err(|error| VectorError::CorruptSnapshot(error.to_string()))
                })
                .collect::<Result<Vec<_>, _>>()?;
            index.insert(VectorRecord::new(id, vector))?;
        }
        Ok(index)
    }

    pub(crate) fn validate_vector(&self, vector: &[f32]) -> Result<(), VectorError> {
        if vector.is_empty() {
            return Err(VectorError::EmptyVector);
        }
        if vector.len() != self.config.dimensions {
            return Err(VectorError::DimensionMismatch {
                expected: self.config.dimensions,
                actual: vector.len(),
            });
        }
        if vector.iter().any(|value| !value.is_finite()) {
            return Err(VectorError::CorruptSnapshot(
                "vectors must contain finite values".into(),
            ));
        }
        Ok(())
    }

    pub(crate) fn neighbors_for(&self, vector: &[f32]) -> Result<Vec<usize>, VectorError> {
        let limit = match &self.config.kind {
            IndexKind::Exact => 0,
            IndexKind::HnswReady(params) => params.max_neighbors,
        };
        if limit == 0 || self.records.is_empty() {
            return Ok(Vec::new());
        }

        let mut scored = self
            .records
            .iter()
            .enumerate()
            .map(|(index, record)| {
                self.config
                    .metric
                    .score(vector, &record.vector)
                    .map(|score| (index, score))
            })
            .collect::<Result<Vec<_>, _>>()?;
        scored.sort_by(|left, right| left.1.partial_cmp(&right.1).unwrap_or(Ordering::Equal));
        Ok(scored
            .into_iter()
            .take(limit)
            .map(|(index, _)| index)
            .collect())
    }
}
