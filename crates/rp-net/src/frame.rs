#[allow(unused_imports)]
use thiserror::Error as ThisError;

pub type Result<T, E = FrameError> = std::result::Result<T, E>;
pub(crate) const LEN_PREFIX_BYTES: usize = 4;
#[derive(Debug, Clone, PartialEq, Eq, ThisError)]
pub enum FrameError {
    #[error("frame size {size} exceeds max {max}")]
    FrameTooLarge { size: usize, max: usize },
    #[error("incomplete frame: expected {expected} bytes, got {actual}")]
    IncompleteFrame { expected: usize, actual: usize },
    #[error("frame has {extra} trailing bytes")]
    TrailingBytes { extra: usize },
    #[error("frame size {size} cannot fit into u32 length prefix")]
    LengthOverflow { size: usize },
}
pub fn encode_frame(payload: &[u8], max_frame_size: usize) -> Result<Vec<u8>> {
    ensure_frame_size(payload.len(), max_frame_size)?;
    let len = u32::try_from(payload.len()).map_err(|_| FrameError::LengthOverflow {
        size: payload.len(),
    })?;

    let mut frame = Vec::with_capacity(LEN_PREFIX_BYTES + payload.len());
    frame.extend_from_slice(&len.to_be_bytes());
    frame.extend_from_slice(payload);
    Ok(frame)
}
pub fn decode_frame(frame: &[u8], max_frame_size: usize) -> Result<Vec<u8>> {
    if frame.len() < LEN_PREFIX_BYTES {
        return Err(FrameError::IncompleteFrame {
            expected: LEN_PREFIX_BYTES,
            actual: frame.len(),
        });
    }

    let size = u32::from_be_bytes(frame[..LEN_PREFIX_BYTES].try_into().expect("prefix length"));
    let size = size as usize;
    ensure_frame_size(size, max_frame_size)?;

    let expected = LEN_PREFIX_BYTES + size;
    if frame.len() < expected {
        return Err(FrameError::IncompleteFrame {
            expected,
            actual: frame.len(),
        });
    }
    if frame.len() > expected {
        return Err(FrameError::TrailingBytes {
            extra: frame.len() - expected,
        });
    }

    Ok(frame[LEN_PREFIX_BYTES..].to_vec())
}
pub(crate) fn ensure_frame_size(size: usize, max: usize) -> Result<()> {
    if size > max {
        return Err(FrameError::FrameTooLarge { size, max });
    }
    Ok(())
}
