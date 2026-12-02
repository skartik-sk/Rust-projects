use crate::*;

#[test]
fn rejects_invalid_batches_before_aggregation() {
    let backend = CpuBackend;
    let aggregator = ProofAggregator::new(backend);

    let err = aggregator
        .aggregate(&[
            Proof::new("circuit-a", vec![1, 2, 3], vec![9]),
            Proof::new("circuit-a", vec![], vec![8]),
        ])
        .expect_err("empty proof bytes must fail validation");

    assert_eq!(err, AggregationError::InvalidProof { index: 1 });
}

#[test]
fn cpu_fallback_is_deterministic_when_device_is_unavailable() {
    let backend = CpuBackend;
    let availability = StaticDeviceAvailability::unavailable("gpu disabled in tests");
    let aggregator = ProofAggregator::with_availability(backend, availability.clone());
    let proofs = vec![
        Proof::new("transfer", vec![1, 2, 3, 4], vec![10, 11]),
        Proof::new("transfer", vec![4, 3, 2, 1], vec![12, 13]),
    ];

    let first = aggregator.aggregate(&proofs).unwrap();
    let second = aggregator.aggregate(&proofs).unwrap();

    assert_eq!(first.digest, second.digest);
    assert_eq!(first.backend, "cpu");
    assert_eq!(first.proof_count, 2);
    assert!(!availability.is_available());
}
