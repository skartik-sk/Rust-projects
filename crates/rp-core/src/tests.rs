use crate::*;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn node_and_request_ids_are_typed_unique_and_displayable() {
    let node_a = NodeId::new();
    let node_b = NodeId::new();
    let request = RequestId::new();

    assert_ne!(node_a, node_b);
    assert_eq!(node_a.to_string().len(), 36);
    assert_eq!(request.to_string().len(), 36);
}

#[test]
fn result_alias_uses_shared_error_type() {
    fn fail() -> Result<()> {
        Err(Error::invalid_input("missing node id"))
    }

    let err = fail().expect_err("expected invalid input");
    assert!(matches!(err, Error::InvalidInput { .. }));
    assert!(err.to_string().contains("missing node id"));
}

#[test]
fn system_clock_reads_wall_clock_time() {
    let now = SystemClock.now();

    assert!(now.duration_since(UNIX_EPOCH).is_ok());
}

#[test]
fn deterministic_clock_starts_at_seed_and_advances() {
    let clock = DeterministicClock::new(UNIX_EPOCH);

    assert_eq!(clock.now(), UNIX_EPOCH);
    clock.advance(Duration::from_secs(7));
    assert_eq!(clock.now(), UNIX_EPOCH + Duration::from_secs(7));
}
