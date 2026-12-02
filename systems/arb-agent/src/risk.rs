#[allow(unused_imports)]
use crate::{
    AmmPool, ArbError, DryRunExecution, DryRunPipeline, EventSource, ExecutionAdapter,
    MempoolEvent, Opportunity, OpportunityDetector, RecordedEventSource, TwoHopDetector,
};
#[allow(unused_imports)]
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct RiskGate {
    pub min_profit: f64,
    pub max_notional: f64,
}
impl RiskGate {
    pub fn new(min_profit: f64, max_notional: f64) -> Self {
        Self {
            min_profit,
            max_notional,
        }
    }

    pub fn allows(&self, opportunity: &Opportunity) -> bool {
        opportunity.amount_in <= self.max_notional && opportunity.expected_profit >= self.min_profit
    }
}
