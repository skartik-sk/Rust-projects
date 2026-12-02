#[allow(unused_imports)]
use crate::{
    DEFAULT_CHUNK_SIZE, LineMatch, LogScanner, MappedLog, NumberedChunk, SplitOnceByte,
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

#[derive(Debug, Error)]
pub enum LogError {
    #[error("failed to open or scan log file: {0}")]
    Io(#[from] std::io::Error),
}
