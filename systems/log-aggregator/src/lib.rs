mod chunks;
mod error;
mod fields;
mod mmap;
mod scanner;

pub(crate) use chunks::{
    NumberedChunk, count_lines_in, iter_lines, line_aligned_chunks, numbered_chunks, strip_cr,
};
pub use error::LogError;
pub(crate) use fields::{SplitOnceByte, contains_bytes, find_key_value};
pub(crate) use mmap::MappedLog;
pub(crate) use scanner::DEFAULT_CHUNK_SIZE;
pub use scanner::{LineMatch, LogScanner, count_lines, grep, top_key_value};

#[cfg(test)]
mod tests;
