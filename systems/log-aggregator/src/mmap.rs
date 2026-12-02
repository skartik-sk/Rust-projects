#[allow(unused_imports)]
use crate::{
    DEFAULT_CHUNK_SIZE, LineMatch, LogError, LogScanner, NumberedChunk, SplitOnceByte,
    contains_bytes, count_lines, count_lines_in, find_key_value, grep, iter_lines,
    line_aligned_chunks, numbered_chunks, strip_cr, top_key_value,
};
#[allow(unused_imports)]
use memmap2::{Mmap, MmapOptions};
#[allow(unused_imports)]
use rayon::prelude::*;
#[allow(unused_imports)]
use std::{collections::HashMap, fs::File, ops::Range, path::Path};
#[allow(unused_imports)]
use thiserror::Error;

pub(crate) struct MappedLog {
    mmap: Option<Mmap>,
}

impl MappedLog {
    pub(crate) fn open(path: impl AsRef<Path>) -> Result<Self, LogError> {
        let file = File::open(path)?;
        if file.metadata()?.len() == 0 {
            return Ok(Self { mmap: None });
        }

        let mmap = unsafe { MmapOptions::new().map(&file)? };
        Ok(Self { mmap: Some(mmap) })
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        self.mmap.as_deref().unwrap_or(&[])
    }

    pub(crate) fn chunks(&self, chunk_size: usize) -> Vec<Range<usize>> {
        line_aligned_chunks(self.bytes(), chunk_size)
    }
}
