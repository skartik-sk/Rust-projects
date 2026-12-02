use crate::*;

#[test]
fn frame_round_trip_uses_big_endian_length_prefix() {
    let payload = b"hello";
    let frame = encode_frame(payload, 1024).expect("encode");

    assert_eq!(&frame[..4], &(payload.len() as u32).to_be_bytes());
    assert_eq!(decode_frame(&frame, 1024).expect("decode"), payload);
}

#[test]
fn encode_and_decode_reject_oversized_frames() {
    let err = encode_frame(b"abcdef", 4).expect_err("oversized encode");
    assert!(matches!(err, FrameError::FrameTooLarge { size: 6, max: 4 }));

    let frame = encode_frame(b"abcdef", 16).expect("encode");
    let err = decode_frame(&frame, 4).expect_err("oversized decode");
    assert!(matches!(err, FrameError::FrameTooLarge { size: 6, max: 4 }));
}

#[test]
fn decode_rejects_incomplete_frames() {
    let err = decode_frame(&[0, 0, 0], 16).expect_err("missing length");
    assert!(matches!(err, FrameError::IncompleteFrame { .. }));

    let err = decode_frame(&[0, 0, 0, 4, b'a'], 16).expect_err("missing payload");
    assert!(matches!(
        err,
        FrameError::IncompleteFrame {
            expected: 8,
            actual: 5
        }
    ));
}
