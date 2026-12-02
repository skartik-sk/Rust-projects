use crate::*;

#[test]
fn detects_profitable_two_hop_fixture_in_dry_run() {
    let source = RecordedEventSource::new(vec![MempoolEvent::swap_hint("pool-a", "pool-b", 100.0)]);
    let detector = TwoHopDetector::new(RiskGate::new(0.5, 1_000.0));
    let mut pipeline = DryRunPipeline::new(source, detector);

    let opportunities = pipeline.scan().unwrap();

    assert_eq!(opportunities.len(), 1);
    assert!(opportunities[0].expected_profit > 0.5);
    assert!(!pipeline.live_trading_enabled());
}

#[test]
fn rejects_unprofitable_fixture_and_keeps_live_trading_disabled() {
    let source = RecordedEventSource::new(vec![MempoolEvent::swap_hint("pool-c", "pool-d", 100.0)]);
    let detector = TwoHopDetector::new(RiskGate::new(1.0, 1_000.0));
    let mut pipeline = DryRunPipeline::new(source, detector);

    let opportunities = pipeline.scan().unwrap();

    assert!(opportunities.is_empty());
    assert!(!pipeline.live_trading_enabled());
}
