#[allow(unused_imports)]
use crate::{
    AmmPool, DryRunExecution, DryRunPipeline, EventSource, ExecutionAdapter, MempoolEvent,
    Opportunity, OpportunityDetector, RecordedEventSource, RiskGate, TwoHopDetector,
};
#[allow(unused_imports)]
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum ArbError {
    InvalidAmount,
    UnknownPool(String),
    LiveTradingDisabled,
}
