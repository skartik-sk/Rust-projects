use crate::*;

#[test]
fn computes_core_distance_metrics() {
    let a = [1.0, 0.0, 0.0];
    let b = [0.0, 1.0, 0.0];
    let c = [2.0, 0.0, 0.0];

    assert_eq!(DistanceMetric::Dot.score(&a, &c).unwrap(), -2.0);
    assert_eq!(DistanceMetric::L2.score(&a, &c).unwrap(), 1.0);
    assert_eq!(DistanceMetric::Cosine.score(&a, &b).unwrap(), 1.0);
    assert_eq!(DistanceMetric::Cosine.score(&a, &c).unwrap(), 0.0);
}

#[test]
fn exact_index_matches_fixture_recall() {
    let mut index = VectorIndex::new(IndexConfig::exact(3, DistanceMetric::Cosine));
    index
        .insert(VectorRecord::new("north", vec![0.0, 1.0, 0.0]))
        .unwrap();
    index
        .insert(VectorRecord::new("east", vec![1.0, 0.0, 0.0]))
        .unwrap();
    index
        .insert(VectorRecord::new("up", vec![0.0, 0.0, 1.0]))
        .unwrap();

    let hits = index.search(&[0.9, 0.1, 0.0], 2).unwrap();

    assert_eq!(hits[0].id, "east");
    assert_eq!(hits[1].id, "north");
}
