mod frame;

pub use frame::{FrameError, Result, decode_frame, encode_frame};

#[cfg(test)]
mod tests;
