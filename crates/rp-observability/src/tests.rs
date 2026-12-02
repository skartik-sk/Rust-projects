use crate::*;

#[test]
fn init_tracing_can_be_called_multiple_times() {
    init_tracing(false);
    init_tracing(false);
    init_tracing(true);

    tracing::info!("tracing initialized");
}
