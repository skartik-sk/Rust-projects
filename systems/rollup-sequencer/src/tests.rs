use crate::*;
use std::sync::{Arc, Barrier};
use std::thread;

#[test]
fn concurrent_ingest_assigns_unique_monotonic_sequences() {
    let sequencer = Arc::new(Sequencer::default());
    let workers = 8;
    let per_worker = 128;
    let barrier = Arc::new(Barrier::new(workers));
    let mut handles = Vec::new();

    for worker in 0..workers {
        let sequencer = Arc::clone(&sequencer);
        let barrier = Arc::clone(&barrier);
        handles.push(thread::spawn(move || {
            barrier.wait();
            (0..per_worker)
                .map(|idx| {
                    sequencer
                        .ingest(format!("{worker}:{idx}").into_bytes())
                        .sequence
                })
                .collect::<Vec<_>>()
        }));
    }

    let mut sequences = handles
        .into_iter()
        .flat_map(|handle| handle.join().unwrap())
        .collect::<Vec<_>>();
    sequences.sort_unstable();

    assert_eq!(sequences.len(), workers * per_worker);
    assert_eq!(
        sequences,
        (1..=(workers * per_worker) as u64).collect::<Vec<_>>()
    );
}

#[test]
fn creates_contiguous_batches_with_state_roots() {
    let sequencer = Sequencer::default();
    for payload in ["a", "b", "c", "d", "e"] {
        sequencer.ingest(payload.as_bytes().to_vec());
    }

    let first = sequencer.create_batch(3).unwrap();
    let second = sequencer.create_batch(3).unwrap();

    assert_eq!(first.range(), 1..=3);
    assert_eq!(second.range(), 4..=5);
    assert_ne!(first.state_root, second.state_root);
    assert_eq!(sequencer.create_batch(1), None);
}
