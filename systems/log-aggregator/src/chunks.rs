#[allow(unused_imports)]
use crate::{
    DEFAULT_CHUNK_SIZE, LineMatch, LogError, LogScanner, MappedLog, SplitOnceByte, contains_bytes,
    count_lines, find_key_value, grep, top_key_value,
};
#[allow(unused_imports)]
use memmap2::{Mmap, MmapOptions};
#[allow(unused_imports)]
use rayon::prelude::*;
#[allow(unused_imports)]
use std::{collections::HashMap, fs::File, ops::Range, path::Path};
#[allow(unused_imports)]
use thiserror::Error;

#[derive(Debug)]
pub(crate) struct NumberedChunk {
    pub(crate) range: Range<usize>,
    pub(crate) first_line: usize,
}
pub(crate) fn numbered_chunks(bytes: &[u8], chunk_size: usize) -> Vec<NumberedChunk> {
    let mut first_line = 1;
    line_aligned_chunks(bytes, chunk_size)
        .into_iter()
        .map(|range| {
            let chunk = NumberedChunk {
                first_line,
                range: range.clone(),
            };
            first_line += count_lines_in(&bytes[range]);
            chunk
        })
        .collect()
}
pub(crate) fn line_aligned_chunks(bytes: &[u8], chunk_size: usize) -> Vec<Range<usize>> {
    if bytes.is_empty() {
        return Vec::new();
    }

    let chunk_size = chunk_size.max(1);
    let mut ranges = Vec::new();
    let mut start = 0;
    while start < bytes.len() {
        let mut end = (start + chunk_size).min(bytes.len());
        while end < bytes.len() && bytes[end - 1] != b'\n' {
            end += 1;
        }
        ranges.push(start..end);
        start = end;
    }
    ranges
}
pub(crate) fn count_lines_in(bytes: &[u8]) -> usize {
    if bytes.is_empty() {
        return 0;
    }

    let newline_count = bytes.iter().filter(|byte| **byte == b'\n').count();
    if bytes.last() == Some(&b'\n') {
        newline_count
    } else {
        newline_count + 1
    }
}
pub(crate) fn iter_lines(mut bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    std::iter::from_fn(move || {
        if bytes.is_empty() {
            return None;
        }

        if let Some(newline) = bytes.iter().position(|byte| *byte == b'\n') {
            let line = &bytes[..newline];
            bytes = &bytes[newline + 1..];
            Some(strip_cr(line))
        } else {
            let line = bytes;
            bytes = &[];
            Some(strip_cr(line))
        }
    })
}
pub(crate) fn strip_cr(line: &[u8]) -> &[u8] {
    line.strip_suffix(b"\r").unwrap_or(line)
}
