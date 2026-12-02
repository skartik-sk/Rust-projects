#[allow(unused_imports)]
use crate::{
    AmmPool, ArbError, DryRunPipeline, EventSource, MempoolEvent, Opportunity, OpportunityDetector,
    RecordedEventSource, RiskGate, TwoHopDetector,
};
#[allow(unused_imports)]
use std::collections::HashMap;

pub trait ExecutionAdapter {
    fn submit(&self, opportunity: &Opportunity) -> Result<(), ArbError>;
}
#[derive(Clone, Debug, Default)]
pub struct DryRunExecution;
impl ExecutionAdapter for DryRunExecution {
    fn submit(&self, _opportunity: &Opportunity) -> Result<(), ArbError> {
        Ok(())
    }
}
#[cfg(feature = "live-trading")]
pub trait LiveExecutionAdapter: ExecutionAdapter {
    fn live_trading_enabled(&self) -> bool;
}
