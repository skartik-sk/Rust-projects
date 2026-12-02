#[allow(unused_imports)]
use crate::{
    LogError, MappedLog, NumberedChunk, SplitOnceByte, contains_bytes, count_lines_in,
    find_key_value, iter_lines, line_aligned_chunks, numbered_chunks, strip_cr,
};
#[allow(unused_imports)]
use memmap2::{Mmap, MmapOptions};
#[allow(unused_imports)]
use rayon::prelude::*;
#[allow(unused_imports)]
use std::{collections::HashMap, fs::File, ops::Range, path::Path};
#[allow(unused_imports)]
use thiserror::Error;

pub(crate) const DEFAULT_CHUNK_SIZE: usize = 1024 * 1024;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LineMatch {
    pub line_number: usize,
    pub line: Vec<u8>,
}
#[derive(Clone, Debug)]
pub struct LogScanner {
    chunk_size: usize,
}
impl Default for LogScanner {
    fn default() -> Self {
        Self {
            chunk_size: DEFAULT_CHUNK_SIZE,
        }
    }
}
impl LogScanner {
    pub fn with_chunk_size(chunk_size: usize) -> Self {
        Self {
            chunk_size: chunk_size.max(1),
        }
    }

    pub fn count_lines(&self, path: impl AsRef<Path>) -> Result<usize, LogError> {
        let mapped = MappedLog::open(path)?;
        if mapped.bytes().is_empty() {
            return Ok(0);
        }

        Ok(mapped
            .chunks(self.chunk_size)
            .par_iter()
            .map(|range| count_lines_in(&mapped.bytes()[range.clone()]))
            .sum())
    }

    pub fn grep(&self, path: impl AsRef<Path>, pattern: &[u8]) -> Result<Vec<LineMatch>, LogError> {
        let mapped = MappedLog::open(path)?;
        if pattern.is_empty() || mapped.bytes().is_empty() {
            return Ok(Vec::new());
        }

        let chunks = numbered_chunks(mapped.bytes(), self.chunk_size);
        let mut matches = chunks
            .par_iter()
            .flat_map_iter(|chunk| {
                iter_lines(&mapped.bytes()[chunk.range.clone()])
                    .scan(chunk.first_line, |line_number, line| {
                        let current = *line_number;
                        *line_number += 1;
                        Some((current, line))
                    })
                    .filter(|(_, line)| contains_bytes(line, pattern))
                    .map(|(line_number, line)| LineMatch {
                        line_number,
                        line: line.to_vec(),
                    })
            })
            .collect::<Vec<_>>();
        matches.sort_by_key(|line_match| line_match.line_number);
        Ok(matches)
    }

    pub fn top_key_value(
        &self,
        path: impl AsRef<Path>,
        key: &[u8],
        limit: usize,
    ) -> Result<Vec<(Vec<u8>, usize)>, LogError> {
        let mapped = MappedLog::open(path)?;
        if key.is_empty() || limit == 0 || mapped.bytes().is_empty() {
            return Ok(Vec::new());
        }

        let mut counts = mapped
            .chunks(self.chunk_size)
            .par_iter()
            .map(|range| {
                let mut local = HashMap::<Vec<u8>, usize>::new();
                for line in iter_lines(&mapped.bytes()[range.clone()]) {
                    if let Some(value) = find_key_value(line, key) {
                        *local.entry(value.to_vec()).or_insert(0) += 1;
                    }
                }
                local
            })
            .reduce(HashMap::new, |mut left, right| {
                for (value, count) in right {
                    *left.entry(value).or_insert(0) += count;
                }
                left
            });

        let mut ranked = counts.drain().collect::<Vec<_>>();
        ranked.sort_by(|(left_value, left_count), (right_value, right_count)| {
            right_count
                .cmp(left_count)
                .then_with(|| left_value.cmp(right_value))
        });
        ranked.truncate(limit);
        Ok(ranked)
    }
}
pub fn count_lines(path: impl AsRef<Path>) -> Result<usize, LogError> {
    LogScanner::default().count_lines(path)
}
pub fn grep(path: impl AsRef<Path>, pattern: &[u8]) -> Result<Vec<LineMatch>, LogError> {
    LogScanner::default().grep(path, pattern)
}
pub fn top_key_value(
    path: impl AsRef<Path>,
    key: &[u8],
    limit: usize,
) -> Result<Vec<(Vec<u8>, usize)>, LogError> {
    LogScanner::default().top_key_value(path, key, limit)
}
