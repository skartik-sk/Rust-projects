use crate::*;

#[test]
fn binary_frame_round_trips() {
    let tx = Transaction::new(TxId::from_bytes([7; 32]), b"payload".to_vec());
    let frame = Frame::Transactions(vec![tx.clone()]);

    let encoded = frame.encode();
    let decoded = Frame::decode(&encoded).unwrap();

    assert_eq!(decoded, frame);
}

#[test]
fn mempool_suppresses_duplicate_transactions() {
    let mut pool = Mempool::default();
    let tx = Transaction::new(TxId::from_bytes([1; 32]), b"same".to_vec());

    assert!(pool.insert(tx.clone()));
    assert!(!pool.insert(tx));
    assert_eq!(pool.len(), 1);
}

#[test]
fn routing_table_keeps_nearest_peers_and_summary_converges() {
    let local = PeerId::from_bytes([0; 32]);
    let mut routes = RoutingTable::new(local, 2);
    let peer_a = PeerId::from_bytes([1; 32]);
    let peer_b = PeerId::from_bytes([2; 32]);
    let peer_far = PeerId::from_bytes([250; 32]);

    routes.insert(peer_far);
    routes.insert(peer_b);
    routes.insert(peer_a);

    let nearest = routes.nearest(&TxId::from_bytes([1; 32]), 2);
    assert_eq!(nearest, vec![peer_a, peer_b]);

    let tx_a = Transaction::new(TxId::from_bytes([10; 32]), vec![10]);
    let tx_b = Transaction::new(TxId::from_bytes([11; 32]), vec![11]);
    let mut left = Mempool::default();
    let mut right = Mempool::default();
    left.insert(tx_a.clone());
    right.insert(tx_b.clone());

    let left_missing = left.missing_from_summary(&right.summary());
    let right_missing = right.missing_from_summary(&left.summary());
    right.extend(left_missing);
    left.extend(right_missing);

    assert!(left.contains(&tx_a.id));
    assert!(left.contains(&tx_b.id));
    assert_eq!(left.summary(), right.summary());
}
